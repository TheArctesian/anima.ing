#include "Setup.h"
#include "Review.h"
#include "Storage.h"
#include "GlobalStorage.h"
#include "JobQueue.h"
#include <QFile>
#include <QJsonDocument>
#include <QJsonObject>
#include <QScrollArea>
#include <QHBoxLayout>
#include <QMessageBox>
#include <QPushButton>
#include <QSignalBlocker>
#include <QProcess>
#include <QSaveFile>
#include <QTimer>
#include <algorithm>

QString diskText(const QJsonObject& disk) {
    const auto model = disk["model"].toString().trimmed();
    const auto serial = disk["serial"].toString().trimmed();
    const auto hints = storageHints(disk);
    return QString("%1 · %2 GiB%3%4")
        .arg(model.isEmpty() ? disk["path"].toString() : model)
        .arg(disk["size"].toVariant().toLongLong() / (1024*1024*1024))
        .arg(serial.isEmpty() ? QString{} : " · Serial: " + serial)
        .arg(model.isEmpty() ? QString{} : " · " + disk["path"].toString()) + (hints.isEmpty() ? QString{} : " · " + hints);
}
static bool needsRelease(const QJsonObject& disk) { return disk["release"].toBool(); }
static QJsonArray linked(const QJsonObject& disk) { return disk["linked"].toArray(); }

// Selection only changes the plan. The final Review authorizes each disk.
static bool confirmRelease(QWidget* parent, const QJsonObject& disk, const QJsonArray& disks) {
    if (!needsRelease(disk)) return true;
    const auto group = linked(disk);
    QMessageBox dialog(QMessageBox::Warning, "Erase old volumes?", {}, QMessageBox::Cancel, parent);
    dialog.setTextFormat(Qt::PlainText);
    if (group.isEmpty()) {
        dialog.setText(diskText(disk) + "\n\n" + disk["reason"].toString());
    } else {
        QStringList names;
        for (const auto& value : disks) {
            const auto member = value.toObject();
            if (group.contains(member["path"])) names << diskText(member);
        }
        dialog.setWindowTitle("Linked drives detected");
        dialog.setText(QString("These %1 drives share storage. Installation will erase all data on all %1 drives.").arg(names.size()));
        dialog.setInformativeText(names.join("\n") + "\n\nEach additional drive will become a separate data volume.");
    }
    auto* select = dialog.addButton(group.isEmpty() ? "Select drive" : "Select all linked drives", QMessageBox::AcceptRole);
    dialog.setDefaultButton(QMessageBox::Cancel);
    dialog.exec();
    return dialog.clickedButton() == select;
}

static void checkGroup(const QList<QCheckBox*>& rows, const QJsonArray& group, bool checked) {
    for (auto* row : rows) {
        if (!group.contains(row->property("disk").toString())) continue;
        QSignalBlocker blocker(row);
        row->setChecked(checked);
    }
}
// An optical drive is a "rom" device: the inventory gives it the generic reason of a partition.
static QString excludedText(const QJsonObject& disk) {
    if (installerMedium(disk)) return "Installer media — " + diskText(disk);
    const auto reason = disk["type"].toString() == "rom" ? QString("Optical drive.") : disk["reason"].toString();
    return "Excluded — " + diskText(disk) + (reason.isEmpty() ? QString{} : " · " + reason);
}
// Devices that cannot hold Anima OS, listed behind a collapsed toggle.
static QWidget* excludedDrives(const QJsonArray& disks, QWidget* parent) {
    auto* content = new QWidget(parent); auto* list = new QVBoxLayout(content);
    list->setContentsMargins(12,0,0,0); list->setSpacing(8); int count = 0;
    for (const auto& value : disks) {
        const auto disk = value.toObject(); const auto type = disk["type"].toString();
        if (disk["eligible"].toBool() || (type != "disk" && type != "rom")) continue;
        auto* label = description(excludedText(disk), content);
        label->setObjectName("animaMuted"); list->addWidget(label); ++count;
    }
    auto* group = disclosure(QString("Drives not shown (%1)").arg(count), content, parent);
    if (!count) group->hide();
    return group;
}
static const QString inventoryPath = "/run/anima-installer-disks.json";
static bool saveInventory(const QByteArray& bytes) {
    QSaveFile file(inventoryPath);
    return file.open(QIODevice::WriteOnly) && file.write(bytes) == bytes.size() && file.commit();
}

void Setup::storage() {
    QFile profiles("/run/anima-installer-profiles.json");
    if (!profiles.open(QIODevice::ReadOnly)) {
        layout->addWidget(description("Hardware checks failed. Restart the installer.", page));
        return;
    }
    const auto machine = QJsonDocument::fromJson(profiles.readAll()).object();
    const auto problem = machine["firmware_problem"].toString();
    if (!problem.isEmpty() || !machine.contains("firmware_problem")) {
        layout->addWidget(description(problem.isEmpty() ? "Firmware checks failed. Restart the installer." : problem, page));
        return;
    }
    const auto advice = machine["storage_advice"].toString();
    if (!advice.isEmpty()) layout->addWidget(description(advice, page));
    auto* header = new QHBoxLayout;
    scanStatus = description({}, page);
    rescan = new QPushButton("Rescan drives", page);
    rescan->setObjectName("animaRescan");
    header->addWidget(scanStatus, 1);
    reset = new QPushButton("Reset storage…", page);
    reset->setObjectName("animaResetStorage");
    reset->setEnabled(false);
    header->addWidget(reset);
    header->addWidget(rescan);
    connect(reset, &QPushButton::clicked, this, &Setup::resetStorage);
    layout->addLayout(header);
    selectionWarning = description({}, page);
    selectionWarning->hide();
    layout->addWidget(selectionWarning);
    driveLayout = new QVBoxLayout;
    layout->addLayout(driveLayout, 1);
    connect(rescan, &QPushButton::clicked, this, &Setup::refreshDrives);

    QFile file(inventoryPath);
    if (file.open(QIODevice::ReadOnly)) {
        const auto snapshot = QJsonDocument::fromJson(file.readAll());
        if (snapshot.isArray()) {
            disks = snapshot.array();
            populateDrives(true);
            return;
        }
    }
    scanStatus->setText("Could not read the drive list. Rescan drives to try again.");
}

void Setup::refreshDrives() {
    rescan->setEnabled(false);
    reset->setEnabled(false);
    selectionWarning->clear();
    selectionWarning->hide();
    scanStatus->setText("Scanning drives…");
    // No selection or erase consent survives a scan, even a failed one.
    auto* gs = Calamares::JobQueue::instance()->globalStorage();
    gs->remove("animaAuthorizedDisks");
    gs->insert("animaSelectedDisks", QVariantList{});
    systemDisk = nullptr;
    dataDisks.clear();
    disks = {};
    emit nextStatusChanged(false);
    while (auto* item = driveLayout->takeAt(0)) {
        delete item->widget();
        delete item;
    }

    auto* scan = new QProcess(this);
    const auto finish = [this, scan](bool success) {
        scan->deleteLater();
        rescan->setEnabled(true);
        const auto bytes = scan->readAllStandardOutput();
        const auto snapshot = QJsonDocument::fromJson(bytes);
        if (!success || !snapshot.isArray() || !saveInventory(bytes)) {
            scanStatus->setText("Could not refresh the drive list. Check the connections and rescan.");
            return;
        }
        disks = snapshot.array();
        populateDrives(false);
    };
    connect(scan, qOverload<int,QProcess::ExitStatus>(&QProcess::finished), this,
        [finish](int code, QProcess::ExitStatus status) { finish(status == QProcess::NormalExit && code == 0); });
    connect(scan, &QProcess::errorOccurred, this,
        [finish](QProcess::ProcessError error) { if (error == QProcess::FailedToStart) finish(false); });
    QTimer::singleShot(45000, scan, [scan] { if (scan->state() != QProcess::NotRunning) scan->kill(); });
    scan->start("@scanDrives@", QStringList{});
}

void Setup::populateDrives(bool initial) {
    const auto eligible = std::count_if(disks.begin(), disks.end(), [](const auto& value) { return value.toObject()["eligible"].toBool(); });
    previousSystem = 0;
    reset->setEnabled(eligible > 0);
    if (!eligible) scanStatus->setText("No installation disk is available. Check the excluded drives or rescan.");
    else scanStatus->setText(eligible == 1 ? "Choose the disk to install Anima OS on." : "Choose an installation disk and any additional data drives.");
    driveLayout->addSpacing(12);
    driveLayout->addWidget(description("Install Anima OS on",page));
    systemDisk = new QComboBox(page); systemDisk->setObjectName("animaSystemDisk");
    systemDisk->addItem("Choose an installation disk…", "");
    for (const auto& value : disks) {
        auto disk = value.toObject();
        if (disk["eligible"].toBool()) systemDisk->addItem(diskText(disk) + (!linked(disk).isEmpty() ? " · Linked drives" : needsRelease(disk) ? " · Reset required" : ""), disk["path"].toString());
    }
    systemDisk->setMaximumWidth(720); driveLayout->addWidget(systemDisk);
    driveLayout->addWidget(description("This disk will be erased. Its remaining space is available for workloads.",page));
    driveLayout->addSpacing(16);
    // A second eligible disk is the only reason to offer data drives.
    if (systemDisk->count() > 2) dataDrives();
    driveLayout->addWidget(excludedDrives(disks, page));
    if (systemDisk->count() <= 2) driveLayout->addStretch();
    connect(systemDisk, qOverload<int>(&QComboBox::currentIndexChanged), this, [this](int index) {
        QJsonArray oldGroup, newGroup;
        for (const auto& value : disks) {
            const auto disk = value.toObject();
            if (disk["path"].toString() == systemDisk->itemData(previousSystem).toString()) oldGroup = linked(disk);
            if (disk["path"].toString() != systemDisk->currentData().toString()) continue;
            if (!confirmRelease(page, disk, disks)) {
                QSignalBlocker blocker(systemDisk);
                systemDisk->setCurrentIndex(previousSystem);
                return;
            }
            newGroup = linked(disk);
        }
        checkGroup(dataDisks, oldGroup, false);
        checkGroup(dataDisks, newGroup, true);
        previousSystem = index;
        selectionChanged();
    });
    if (initial && systemDisk->count() == 2) {
        for (const auto& value : disks) {
            const auto disk = value.toObject();
            if (disk["path"].toString() == systemDisk->itemData(1).toString() && !needsRelease(disk)) systemDisk->setCurrentIndex(1);
        }
    }
    selectionChanged();
}
void Setup::dataDrives() {
    driveLayout->addWidget(description("Additional data drives — optional", page));
    auto* scroll = new QScrollArea(page); auto* rows = new QWidget(scroll); auto* list = new QVBoxLayout(rows);
    scroll->setWidgetResizable(true); scroll->setWidget(rows); driveLayout->addWidget(scroll);
    for (const auto& value : disks) {
        auto disk = value.toObject();
        if (!disk["eligible"].toBool()) continue;
        auto* row = new QWidget(rows); row->setObjectName("animaDiskRow");
        auto* columns = new QHBoxLayout(row); columns->setContentsMargins(0,12,0,12);
        auto* check = new QCheckBox(row); columns->addWidget(check);
        columns->addWidget(description(diskText(disk) + (needsRelease(disk) ? "\n" + disk["reason"].toString() : QString{}),row),1);
        auto* action = description("Leave untouched",row); action->setObjectName("diskAction"); columns->addWidget(action);
        list->addWidget(row);
        check->setProperty("disk", disk["path"].toString());
        check->setProperty("label", diskText(disk));
        dataDisks.append(check);
        connect(check, &QCheckBox::toggled, this, [this, check, disk] {
            if (check->isChecked() && !confirmRelease(page, disk, disks)) {
                QSignalBlocker blocker(check);
                check->setChecked(false);
                return;
            }
            checkGroup(dataDisks, linked(disk), check->isChecked());
            selectionChanged();
        });
    }
    list->addStretch();
    driveLayout->addWidget(description("Added drives become separate data volumes, not a RAID array. Unselected drives stay untouched. Disk encryption is not available.",page));
}
// Check the final selection so a linked group and a change of system disk
// count exactly the data volumes that the installer will create.
QString selectionProblem(const QJsonArray& disks, const QVariantList& selected, const QString& system) {
    if (disks.isEmpty()) return {};
    const auto dataCount = selected.size() - (system.isEmpty() ? 0 : 1);
    const int limit = disks.at(0).toObject()["max_data_drives"].toInt(-1);
    if (dataCount > 0 && limit < 0)
        return "The data drive limit is unavailable. Rescan drives or select only the installation disk.";
    if (limit >= 0 && dataCount > limit)
        return QString("You selected %1 data drives. Select at most %2. Linked drives count separately.")
            .arg(dataCount).arg(limit);
    QStringList previous;
    for (const auto& value : disks) {
        const auto disk = value.toObject();
        const auto path = disk["path"].toString();
        if (disk["anima_labels"].toBool() && !selected.contains(path)) previous << path;
    }
    if (!system.isEmpty() && !previous.isEmpty())
        return QString("Previous Anima installation on %1. Select those drives only if you want to erase them. To keep them, shut down and disconnect them before installing.").arg(previous.join(", "));
    return {};
}
void Setup::selectionChanged() {
    QVariantList selected;
    const auto system = systemDisk->currentData().toString();
    if (!system.isEmpty()) selected.append(system);
    QJsonArray required;
    for (const auto& value : disks) {
        const auto disk = value.toObject();
        if (disk["path"].toString() == system) required = linked(disk);
    }
    for (auto* check : dataDisks) {
        const auto path = check->property("disk").toString();
        const bool isSystem = path == system;
        if (isSystem) { QSignalBlocker blocker(check); check->setChecked(false); }
        check->setEnabled(!isSystem && !required.contains(path));
        check->parentWidget()->setVisible(!isSystem);
        auto* action=check->parentWidget()->findChild<QLabel*>("diskAction");
        action->setText(required.contains(path) ? "Linked · Erase & add" : check->isChecked() ? "Erase & add" : "Leave untouched");
        action->setStyleSheet(check->isChecked() ? "color:#CA888F" : "color:#A4A8B0");
        if (check->isChecked()) selected.append(path);
    }
    const auto problem = selectionProblem(disks, selected, system);
    selectionWarning->setText(problem);
    selectionWarning->setVisible(!problem.isEmpty());
    auto* gs = Calamares::JobQueue::instance()->globalStorage();
    gs->insert("animaSelectedDisks", selected);
    gs->remove("animaAuthorizedDisks");
    emit nextStatusChanged(isNextEnabled());
}
