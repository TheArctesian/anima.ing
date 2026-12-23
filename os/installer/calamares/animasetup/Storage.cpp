#include "Setup.h"
#include "Review.h"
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
#include <algorithm>

static QString diskText(const QJsonObject& disk) {
    const auto model = disk["model"].toString().trimmed();
    const auto serial = disk["serial"].toString().trimmed();
    return QString("%1 · %2 GiB%3%4")
        .arg(model.isEmpty() ? disk["path"].toString() : model)
        .arg(disk["size"].toVariant().toLongLong() / (1024*1024*1024))
        .arg(serial.isEmpty() ? QString{} : " · Serial: " + serial)
        .arg(model.isEmpty() ? QString{} : " · " + disk["path"].toString());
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
        dialog.setText(QString("These %1 drives share LVM or RAID storage. Installation will erase all data on all %1 drives.").arg(names.size()));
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
void Setup::storage() {
    QFile file("/run/anima-installer-disks.json");
    if (file.open(QIODevice::ReadOnly)) disks = QJsonDocument::fromJson(file.readAll()).array();
    const auto eligible = std::count_if(disks.begin(), disks.end(), [](const auto& value) { return value.toObject()["eligible"].toBool(); });
    layout->addWidget(description(eligible == 1 ? "Choose the disk to install Anima OS on." : "Choose an installation disk and any additional data drives.", page));
    layout->addSpacing(12);
    layout->addWidget(description("Install Anima OS on",page));
    systemDisk = new QComboBox(page); systemDisk->setObjectName("animaSystemDisk");
    systemDisk->addItem("Choose an installation disk…", "");
    for (const auto& value : disks) {
        auto disk = value.toObject();
        if (disk["eligible"].toBool()) systemDisk->addItem(diskText(disk) + (!linked(disk).isEmpty() ? " · Linked drives" : needsRelease(disk) ? " · Old volumes" : ""), disk["path"].toString());
    }
    systemDisk->setMaximumWidth(720); layout->addWidget(systemDisk);
    layout->addWidget(description("This disk will be erased. Its remaining space is available for workloads.",page));
    layout->addSpacing(16);
    // A second eligible disk is the only reason to offer data drives.
    if (systemDisk->count() > 2) dataDrives();
    layout->addWidget(excludedDrives(disks, page));
    if (systemDisk->count() <= 2) layout->addStretch();
    connect(systemDisk, qOverload<int>(&QComboBox::currentIndexChanged), this, [this, previous = 0](int index) mutable {
        QJsonArray oldGroup, newGroup;
        for (const auto& value : disks) {
            const auto disk = value.toObject();
            if (disk["path"].toString() == systemDisk->itemData(previous).toString()) oldGroup = linked(disk);
            if (disk["path"].toString() != systemDisk->currentData().toString()) continue;
            if (!confirmRelease(page, disk, disks)) {
                QSignalBlocker blocker(systemDisk);
                systemDisk->setCurrentIndex(previous);
                return;
            }
            newGroup = linked(disk);
        }
        checkGroup(dataDisks, oldGroup, false);
        checkGroup(dataDisks, newGroup, true);
        previous = index;
        selectionChanged();
    });
    if (systemDisk->count() == 2) {
        for (const auto& value : disks) {
            const auto disk = value.toObject();
            if (disk["path"].toString() == systemDisk->itemData(1).toString() && !needsRelease(disk)) systemDisk->setCurrentIndex(1);
        }
    }
    selectionChanged();
}
void Setup::dataDrives() {
    layout->addWidget(description("Additional data drives — optional", page));
    auto* scroll = new QScrollArea(page); auto* rows = new QWidget(scroll); auto* list = new QVBoxLayout(rows);
    scroll->setWidgetResizable(true); scroll->setWidget(rows); layout->addWidget(scroll);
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
    layout->addWidget(description("Added drives become separate data volumes, not a RAID array. Unselected drives stay untouched. Disk encryption is not available.",page));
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
    auto* gs = Calamares::JobQueue::instance()->globalStorage();
    gs->insert("animaSelectedDisks", selected);
    gs->remove("animaAuthorizedDisks");
    emit nextStatusChanged(isNextEnabled());
}
