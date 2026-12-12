#include "Network.h"
#include <QLabel>
#include <QVBoxLayout>
#include <QPushButton>
#include <QScrollArea>
#include <QProcess>
#include <QDialog>
#include <QDialogButtonBox>
#include <QLineEdit>
#include <QTimer>
#include <QCheckBox>
#include <QFile>
#include <QUuid>
#include <algorithm>
#include <QRegularExpression>
#include <fcntl.h>
#include <unistd.h>

QLabel* description(const QString& text, QWidget* parent);
class NetworkName : public QLabel {
public:
    NetworkName(const QString& name, QWidget* parent) : QLabel(name,parent), fullName(name) {
        setTextFormat(Qt::PlainText); setSizePolicy(QSizePolicy::Ignored,QSizePolicy::Preferred);
        setAccessibleName(name); setToolTip("<qt>" + name.toHtmlEscaped() + "</qt>");
    }
protected:
    void resizeEvent(QResizeEvent* event) override {
        QLabel::resizeEvent(event);
        setText(fontMetrics().elidedText(fullName,Qt::ElideRight,width()));
    }
private:
    QString fullName;
};
// NetworkManager asked a secret agent for the password of `nmcli --ask`, and the installer has
// none ("no secrets: No agents were available"). The password goes in the profile instead: a
// keyfile owned by root with mode 0600, which the installed system copies with its profiles.
enum class KeyManagement { Open, WpaPsk, Sae, Unsupported };
static KeyManagement keyManagement(const QString& security) {
    const auto words = security.split(' ',Qt::SkipEmptyParts);
    if (words.isEmpty() || words == QStringList{"--"}) return KeyManagement::Open;
    if (words.contains("802.1X") || words.contains("WEP")) return KeyManagement::Unsupported;
    if (words.contains("WPA3") && !words.contains("WPA1") && !words.contains("WPA2")) return KeyManagement::Sae;
    return KeyManagement::WpaPsk;
}
static bool acceptsPassword(KeyManagement key, const QString& password) {
    if (key == KeyManagement::Sae) return !password.isEmpty();
    static const QRegularExpression hex("^[0-9A-Fa-f]{64}$");
    return (password.size() >= 8 && password.size() <= 63) || hex.match(password).hasMatch();
}
static QString keyfileValue(const QString& value) {
    QString text;
    for (qsizetype i = 0; i < value.size(); ++i) {
        const auto c = value[i];
        if (c == '\\') text += "\\\\";
        else if (c == '\n') text += "\\n";
        else if (c == '\t') text += "\\t";
        else if (c == '\r') text += "\\r";
        else if (c == ' ' && i == 0) text += "\\s";
        else text += c;
    }
    return text;
}
static QByteArray keyfile(const QString& uuid, const WifiNetwork& network, KeyManagement key, const QString& password) {
    QString ssid;
    for (const auto byte : network.name.toUtf8()) ssid += QString::number(static_cast<unsigned char>(byte)) + ';';
    QString text = "[connection]\nid=" + keyfileValue(network.name) + "\nuuid=" + uuid + "\ntype=wifi\ninterface-name=" + network.device
        + "\n\n[wifi]\nmode=infrastructure\nssid=" + ssid + "\n\n[wifi-security]\nkey-mgmt=" + (key == KeyManagement::Sae ? "sae" : "wpa-psk")
        + "\npsk=" + keyfileValue(password) + "\n\n[ipv4]\nmethod=auto\n\n[ipv6]\nmethod=auto\n";
    auto bytes = text.toUtf8(); text.fill(QChar(0)); return bytes;
}
static bool writePrivate(const QString& path, QByteArray& text) {
    const auto name = QFile::encodeName(path);
    const int file = ::open(name.constData(),O_WRONLY|O_CREAT|O_EXCL|O_CLOEXEC,0600);
    bool written = file >= 0;
    for (qsizetype done = 0; written && done < text.size();) {
        const auto count = ::write(file,text.constData()+done,text.size()-done);
        written = count > 0; done += count;
    }
    if (file >= 0) { written = ::fsync(file) == 0 && written; ::close(file); }
    if (!written) ::unlink(name.constData());
    text.fill(0); return written;
}
static QString askPassword(QWidget* page, const QString& name, bool& accepted) {
    QDialog dialog(page,Qt::Dialog|Qt::FramelessWindowHint); dialog.setObjectName("animaNetworkDialog");
    dialog.resize(qMin(440,page->width()),280);
    auto* form = new QVBoxLayout(&dialog); form->setContentsMargins(24,24,24,24); form->setSpacing(16);
    auto* heading = description("Connect to Wi-Fi",&dialog); heading->setObjectName("animaDialogHeading"); form->addWidget(heading);
    form->addWidget(description(name,&dialog));
    auto* label = description("Password",&dialog); form->addWidget(label);
    auto* password = new QLineEdit(&dialog); password->setEchoMode(QLineEdit::Password);
    password->setAccessibleName("Wi-Fi password"); label->setBuddy(password); form->addWidget(password);
    auto* reveal = new QCheckBox("Show password",&dialog); form->addWidget(reveal);
    QObject::connect(reveal,&QCheckBox::toggled,password,[password](bool shown) { password->setEchoMode(shown ? QLineEdit::Normal : QLineEdit::Password); });
    auto* buttons = new QDialogButtonBox(QDialogButtonBox::Cancel|QDialogButtonBox::Ok,&dialog);
    buttons->button(QDialogButtonBox::Ok)->setText("Connect"); buttons->button(QDialogButtonBox::Ok)->setObjectName("view-button-next"); form->addWidget(buttons);
    QObject::connect(buttons,&QDialogButtonBox::accepted,&dialog,&QDialog::accept);
    QObject::connect(buttons,&QDialogButtonBox::rejected,&dialog,&QDialog::reject);
    password->setFocus(); accepted = dialog.exec() == QDialog::Accepted; return password->text();
}
void NetworkPage::scanNetworks() {
    if (!wifiAvailable || !radioEnabled || connecting || scan->state() != QProcess::NotRunning) return;
    scanned = true; scanGeneration = generation; refresh->setEnabled(false); refresh->setText("Refreshing…");
    showMessage("Looking for Wi-Fi networks…");
    scan->start("nmcli", {"--wait","15","-t","-f","DEVICE,BSSID,SSID,SIGNAL,SECURITY,IN-USE","device","wifi","list","--rescan","yes"});
}
void NetworkPage::readNetworks(int code) {
    const auto output = QString::fromUtf8(scan->readAllStandardOutput()); scan->readAllStandardError();
    refresh->setText("Refresh"); refresh->setEnabled(!connecting);
    if (!wifiAvailable || !radioEnabled) return;
    if (scanGeneration != generation) { scanNetworks(); return; }
    clearNetworks();
    if (code != 0) { showMessage("Couldn't refresh networks. Try again."); return; }
    QList<WifiNetwork> available;
    for (const auto& line : output.split('\n',Qt::SkipEmptyParts)) {
        const auto values = networkFields(line);
        if (values.size() != 6 || values[2].isEmpty()) continue;
        available.append({values[0],values[1],values[2],values[3],values[4],values[5] == "*"});
    }
    std::stable_sort(available.begin(),available.end(),[](const auto& a, const auto& b) {
        return a.connected != b.connected ? a.connected : a.signal.toInt() > b.signal.toInt();
    });
    QStringList shown;
    for (const auto& network : available) {
        const auto key = network.device + '\n' + network.name + '\n' + network.security;
        if (shown.contains(key)) continue;
        shown.append(key); addNetwork(network);
    }
    if (available.isEmpty()) { showMessage("No Wi-Fi networks found. Refresh to try again, or use advanced settings for a hidden network."); return; }
    message->hide(); networks->show();
}
void NetworkPage::addNetwork(const WifiNetwork& network) {
    auto* row = new QWidget(networks); row->setObjectName("animaNetworkRow");
    auto* box = new QHBoxLayout(row); box->setContentsMargins(0,12,0,12); box->setSpacing(12);
    auto* labels = new QVBoxLayout; labels->setSpacing(4);
    auto* name = new NetworkName(network.name,row); labels->addWidget(name);
    const auto security = network.security.isEmpty() || network.security == "--" ? "Open network" : "Secured";
    auto* detail = description(QString("%1% signal · %2").arg(network.signal,security),row);
    detail->setObjectName("animaMuted"); detail->setSizePolicy(QSizePolicy::Ignored,QSizePolicy::Preferred); labels->addWidget(detail); box->addLayout(labels,1);
    if (network.connected) {
        auto* connected = description("Connected",row); connected->setObjectName("animaNetworkSection"); box->addWidget(connected);
    } else {
        auto* button = new QPushButton("Connect",row); button->setAccessibleName("Connect to " + network.name);
        box->addWidget(button); connect(button,&QPushButton::clicked,this,[this,network] { connectNetwork(network); });
    }
    rows->addWidget(row);
}
void NetworkPage::connectNetwork(const WifiNetwork& network) {
    if (connecting) return;
    const auto key = keyManagement(network.security);
    if (key == KeyManagement::Unsupported) {
        message->setText("This network needs enterprise or WEP settings. Use advanced settings."); message->show(); return;
    }
    bool accepted = key == KeyManagement::Open; QString secret;
    if (!accepted) secret = askPassword(this,network.name,accepted);
    if (!accepted) { secret.fill(QChar(0)); return; }
    if (key != KeyManagement::Open && !acceptsPassword(key,secret)) {
        secret.fill(QChar(0)); message->setText("A WPA password has 8 to 63 characters."); message->show(); return;
    }
    connecting = true; refresh->setEnabled(false); networks->setEnabled(false);
    message->setText("Connecting to " + network.name + "…"); message->show();
    if (key == KeyManagement::Open) {
        connection->start("nmcli", {"--wait","30","device","wifi","connect",network.bssid,"ifname",network.device});
        return;
    }
    profileUuid = QUuid::createUuid().toString(QUuid::WithoutBraces);
    profilePath = "/etc/NetworkManager/system-connections/anima-" + profileUuid + ".nmconnection";
    auto text = keyfile(profileUuid,network,key,secret); secret.fill(QChar(0));
    if (!writePrivate(profilePath,text)) {
        profileUuid.clear(); profilePath.clear(); connecting = false; networks->setEnabled(true); refresh->setEnabled(true);
        message->setText("Couldn't save the network settings. Try again."); return;
    }
    loadingProfile = true;
    connection->start("nmcli", {"connection","load",profilePath});
}
void NetworkPage::connectionFinished(int code) {
    connection->readAllStandardOutput(); connection->readAllStandardError();
    if (loadingProfile) {
        loadingProfile = false;
        if (code == 0) { connection->start("nmcli", {"--wait","30","connection","up","uuid",profileUuid}); return; }
        QFile::remove(profilePath);
    } else if (code != 0 && !profileUuid.isEmpty()) {
        QProcess::startDetached("nmcli", {"connection","delete","uuid",profileUuid});
    }
    profileUuid.clear(); profilePath.clear();
    connecting = false; networks->setEnabled(true); refresh->setEnabled(true);
    if (code != 0) {
        message->setText("Couldn't connect. Check the password and try again. Enterprise networks use advanced settings."); message->show();
        return;
    }
    watchDevices(); scanNetworks();
}
void NetworkPage::turnOnWifi() {
    enableWifi->setEnabled(false);
    auto* process = new QProcess(this);
    auto finish = [this,process](int code) {
        process->readAllStandardOutput(); process->readAllStandardError();
        enableWifi->setEnabled(true);
        if (code == 0) watchDevices();
        else showMessage("Couldn't turn on Wi-Fi. Check your computer's Wi-Fi switch and try again.");
        process->deleteLater();
    };
    connect(process,qOverload<int,QProcess::ExitStatus>(&QProcess::finished),this,[finish](int code, auto) { finish(code); });
    connect(process,&QProcess::errorOccurred,this,[finish](auto error) { if (error == QProcess::FailedToStart) finish(1); });
    QTimer::singleShot(15000,process,[process] { if (process->state() != QProcess::NotRunning) process->kill(); });
    process->start("nmcli", {"radio","wifi","on"});
}
