#include "Network.h"
#include <QLabel>
#include <QFrame>
#include <QVBoxLayout>
#include <QPushButton>
#include <QScrollArea>
#include <QProcess>
#include <QProcessEnvironment>
#include <QTimer>

QLabel* description(const QString& text, QWidget* parent);
// The console token for a connection that is up (status-up-text).
const QString statusUp = "color: #A3BE8C;";
QStringList networkFields(const QString& line) {
    QStringList result; QString word; bool escape = false;
    for (const auto c : line) {
        if (escape) { word += c; escape = false; }
        else if (c == '\\') escape = true;
        else if (c == ':') { result.append(word); word.clear(); }
        else word += c;
    }
    result.append(word); return result;
}
NetworkPage::NetworkPage() {
    buildPage();
    devices = new QProcess(this); radio = new QProcess(this);
    scan = new QProcess(this); connection = new QProcess(this);
    auto environment = QProcessEnvironment::systemEnvironment();
    environment.insert("LC_ALL", "C");
    for (auto* process : {devices, radio, scan, connection}) {
        process->setProcessEnvironment(environment);
        auto* timeout = new QTimer(process); timeout->setSingleShot(true);
        connect(process, &QProcess::started, timeout, [timeout] { timeout->start(45000); });
        connect(timeout, &QTimer::timeout, process, &QProcess::kill);
        connect(process, qOverload<int,QProcess::ExitStatus>(&QProcess::finished), timeout, &QTimer::stop);
    }
    connect(devices, qOverload<int,QProcess::ExitStatus>(&QProcess::finished), this, [this](int code, auto) { readDevices(code); });
    connect(radio, qOverload<int,QProcess::ExitStatus>(&QProcess::finished), this, [this](int code, auto) { readRadio(code); });
    connect(scan, qOverload<int,QProcess::ExitStatus>(&QProcess::finished), this, [this](int code, auto) { readNetworks(code); });
    connect(connection, qOverload<int,QProcess::ExitStatus>(&QProcess::finished), this, [this](int code, auto) { connectionFinished(code); });
    connect(devices, &QProcess::errorOccurred, this, [this](auto error) { if (error == QProcess::FailedToStart) readDevices(1); });
    connect(radio, &QProcess::errorOccurred, this, [this](auto error) { if (error == QProcess::FailedToStart) readRadio(1); });
    connect(scan, &QProcess::errorOccurred, this, [this](auto error) { if (error == QProcess::FailedToStart) readNetworks(1); });
    connect(connection, &QProcess::errorOccurred, this, [this](auto error) { if (error == QProcess::FailedToStart) connectionFinished(1); });
    connect(refresh, &QPushButton::clicked, this, &NetworkPage::scanNetworks);
    auto* timer = new QTimer(this); timer->setInterval(4000);
    connect(timer, &QTimer::timeout, this, &NetworkPage::watchDevices);
    timer->start(); watchDevices();
}
// The Ethernet and Wi-Fi cards follow the console Network page: a raised title row, status on the right.
static const char* const cardStyle =
    "QWidget#animaNetworkRow { border-bottom: 1px solid #2C3036; }"
    "QLabel#animaNetworkSection { font-weight: 500; }"
    "QFrame#animaNetworkCard { background: #23262B; border: 1px solid #2C3036; border-radius: 6px; }"
    "QWidget#animaNetworkCardHeader, QWidget#animaNetworkCardStatus { background: transparent; }"
    "QWidget#animaNetworkCardBody { background: #1B1D21; border-top: 1px solid #2C3036;"
    " border-bottom-left-radius: 5px; border-bottom-right-radius: 5px; }";
static QFrame* networkCard(const QString& title, QWidget* status, QWidget* parent) {
    auto* card = new QFrame(parent); card->setObjectName("animaNetworkCard");
    auto* stack = new QVBoxLayout(card); stack->setContentsMargins(1,1,1,1); stack->setSpacing(0);
    auto* header = new QWidget(card); header->setObjectName("animaNetworkCardHeader");
    auto* row = new QHBoxLayout(header); row->setContentsMargins(16,16,16,16); row->setSpacing(12);
    auto* name = description(title, header); name->setObjectName("animaNetworkSection");
    row->addWidget(name,1); status->setParent(header); row->addWidget(status);
    stack->addWidget(header);
    return card;
}
void NetworkPage::buildPage() {
    setObjectName("animaNetwork"); setStyleSheet(cardStyle);
    auto* box = new QVBoxLayout(this); box->setContentsMargins(32,28,32,24); box->setSpacing(16);
    auto* title = description("Network", this); title->setObjectName("animaHeading"); box->addWidget(title);
    box->addWidget(description("Connect to a network, or continue offline.", this));
    ethernet = description("Checking connection…", this); ethernet->setObjectName("animaMuted");
    ethernet->setWordWrap(false); ethernet->setAlignment(Qt::AlignRight | Qt::AlignVCenter); box->addWidget(networkCard("Ethernet", ethernet, this));
    // Without an adapter the Wi-Fi card is one title row like Ethernet, with the status on the right.
    auto* wifiHeader = new QWidget(this); wifiHeader->setObjectName("animaNetworkCardStatus"); auto* wifiRow = new QHBoxLayout(wifiHeader);
    wifiRow->setContentsMargins(0,0,0,0); wifiRow->setSpacing(12);
    wifiStatus = description({}, wifiHeader); wifiStatus->setObjectName("animaMuted"); wifiStatus->hide();
    wifiStatus->setWordWrap(false); wifiStatus->setAlignment(Qt::AlignRight | Qt::AlignVCenter); wifiRow->addWidget(wifiStatus);
    refresh = new QPushButton("Refresh", wifiHeader); refresh->setAccessibleName("Refresh Wi-Fi networks"); refresh->setVisible(false);
    wifiRow->addWidget(refresh);
    auto* wifi = networkCard("Wi-Fi", wifiHeader, this);
    auto* body = new QWidget(wifi); body->setObjectName("animaNetworkCardBody"); wifiBody = body;
    auto* content = new QVBoxLayout(body); content->setContentsMargins(16,12,16,16); content->setSpacing(12);
    message = description("Checking Wi-Fi…", body); message->setObjectName("animaMuted"); content->addWidget(message);
    enableWifi = new QPushButton("Turn on Wi-Fi", body); enableWifi->hide();
    content->addWidget(enableWifi,0,Qt::AlignLeft);
    connect(enableWifi,&QPushButton::clicked,this,&NetworkPage::turnOnWifi);
    networks = new QScrollArea(body); networks->setWidgetResizable(true); networks->setFrameShape(QFrame::NoFrame);
    networks->setHorizontalScrollBarPolicy(Qt::ScrollBarAlwaysOff); networks->setMinimumHeight(120);
    auto* list = new QWidget; rows = new QVBoxLayout(list); rows->setContentsMargins(0,0,0,0); rows->setSpacing(0);
    rows->setAlignment(Qt::AlignTop); networks->setWidget(list); networks->hide(); content->addWidget(networks,1);
    wifi->layout()->addWidget(body); box->addWidget(wifi);
    auto* advanced = new QPushButton("Advanced settings…", this); advanced->setObjectName("animaAdvanced");
    advanced->setToolTip("Hidden networks, enterprise Wi-Fi and static addresses");
    auto* advancedBox = new QHBoxLayout; advancedBox->addWidget(advanced); advancedBox->addStretch(); box->addLayout(advancedBox);
    auto* note = description("Network settings carry over to your installed system.", this); note->setObjectName("animaMuted"); box->addWidget(note);
    box->addStretch();
    connect(advanced,&QPushButton::clicked,this,[] { QProcess::startDetached("nm-connection-editor", {}); });
}
void NetworkPage::watchDevices() {
    if (devices->state() == QProcess::NotRunning && radio->state() == QProcess::NotRunning)
        devices->start("nmcli", {"-t","-f","DEVICE,TYPE,STATE","device","status"});
}
void NetworkPage::readDevices(int code) {
    const auto output = QString::fromUtf8(devices->readAllStandardOutput()); devices->readAllStandardError();
    if (code != 0) {
        wifiAvailable = false; radioEnabled = false; scanned = false; ++generation;
        ethernet->setText("Connection status unavailable"); ethernet->setStyleSheet({}); refresh->hide(); enableWifi->hide();
        showWifiAdapter(true); showMessage("Couldn't check Wi-Fi. Retrying…"); return;
    }
    QStringList wired; QStringList wifiDevices;
    for (const auto& line : output.split('\n',Qt::SkipEmptyParts)) {
        const auto values = networkFields(line); if (values.size() != 3) continue;
        if (values[1] == "wifi") wifiDevices.append(values[0] + ":" + values[2]);
        if (values[1] == "ethernet") {
            const auto state = values[2] == "connected" ? "Connected" : values[2] == "unavailable" ? "No cable connected" : "Not connected";
            wired.append(state);
        }
    }
    ethernet->setText(wired.isEmpty() ? "No Ethernet adapter detected" : wired.join('\n'));
    ethernet->setStyleSheet(wired.contains("Connected") ? statusUp : QString{});
    wifiDevices.sort();
    const auto signature = wifiDevices.join("\n");
    if (wifiSignature != signature) { ++generation; scanned = false; }
    wifiSignature = signature; wifiAvailable = !wifiDevices.isEmpty();
    showWifiAdapter(wifiAvailable);
    if (!wifiAvailable) {
        scanned = false; radioEnabled = false; refresh->hide(); enableWifi->hide();
        return;
    }
    radio->start("nmcli", {"radio","wifi"});
}
void NetworkPage::readRadio(int code) {
    const auto state = QString::fromUtf8(radio->readAllStandardOutput()).trimmed(); radio->readAllStandardError();
    const bool enabled = code == 0 && state == "enabled";
    if (radioEnabled != enabled) ++generation;
    radioEnabled = enabled;
    enableWifi->setVisible(code == 0 && !radioEnabled);
    refresh->setVisible(radioEnabled); refresh->setEnabled(!connecting && scan->state() == QProcess::NotRunning);
    if (!radioEnabled) {
        scanned = false;
        showMessage(code == 0 ? "Wi-Fi is turned off." : "Couldn't check Wi-Fi. Retrying…");
        return;
    }
    if (!scanned && !connecting) scanNetworks();
}
void NetworkPage::clearNetworks() {
    while (auto* row = rows->takeAt(0)) { delete row->widget(); delete row; }
}
void NetworkPage::showMessage(const QString& text) {
    networks->hide(); message->setText(text); message->show();
}
void NetworkPage::showWifiAdapter(bool present) {
    wifiStatus->setText(present ? QString{} : "No Wi-Fi adapter detected");
    wifiStatus->setVisible(!present); wifiBody->setVisible(present);
}
QWidget* networkPage() { return new NetworkPage; }
