#include "Setup.h"
#include "Storage.h"
#include <QDialog>
#include <QDialogButtonBox>
#include <QPlainTextEdit>
#include <QPushButton>
#include <QSignalBlocker>

// Only prepare a selection. The native installer rechecks every identity
// and its dependencies after the separate erase authorization on Review.
static QVariantList targets(const QJsonArray& disks, const QString& system, bool all) {
    if (system.isEmpty()) return {};
    QJsonArray required;
    for (const auto& value : disks) {
        const auto disk = value.toObject();
        if (disk["path"].toString() == system) required = disk["linked"].toArray();
    }
    QVariantList result{system};
    for (const auto& value : disks) {
        const auto disk = value.toObject();
        const auto path = disk["path"].toString();
        if (path != system && disk["eligible"].toBool() && (all || required.contains(path)))
            result << path;
    }
    return result;
}

static QString preview(const QJsonArray& disks, const QVariantList& selected) {
    QStringList erase, untouched;
    for (const auto& value : disks) {
        const auto disk = value.toObject();
        if (disk["type"].toString() != "disk") continue;
        const auto index = selected.indexOf(disk["path"].toString());
        QString info = diskText(disk);
        if (!disk["reason"].toString().isEmpty()) info += "\n" + disk["reason"].toString();
        if (index < 0) untouched << "Leave untouched — " + info;
        else if (!index) erase.prepend("Erase and install Anima OS — " + info);
        else erase << "Erase and add a separate data volume — " + info;
    }
    return (erase + untouched).join("\n\n");
}

void Setup::resetStorage() {
    QDialog dialog(page);
    dialog.setWindowTitle("Reset storage");
    dialog.resize(680, 480);
    auto* box = new QVBoxLayout(&dialog);
    box->addWidget(description("Choose the system disk. Linked drives must be erased together. This replaces your selection. Nothing changes on disk until you authorize installation on Review.", &dialog));
    auto* choose = new QComboBox(&dialog);
    for (int i = 0; i < systemDisk->count(); ++i)
        choose->addItem(systemDisk->itemText(i), systemDisk->itemData(i));
    choose->setCurrentIndex(systemDisk->currentIndex());
    box->addWidget(choose);
    auto* all = new QCheckBox("Also erase every other eligible drive and add it as a data volume", &dialog);
    all->setVisible(choose->count() > 2);
    box->addWidget(all);
    auto* list = new QPlainTextEdit(&dialog);
    list->setReadOnly(true);
    box->addWidget(list, 1);
    auto* warning = description({}, &dialog);
    box->addWidget(warning);
    auto* actions = new QDialogButtonBox(QDialogButtonBox::Cancel, &dialog);
    auto* apply = actions->addButton("Use this selection", QDialogButtonBox::AcceptRole);
    actions->button(QDialogButtonBox::Cancel)->setDefault(true);
    box->addWidget(actions);
    QVariantList selected;
    const auto update = [&] {
        const auto system = choose->currentData().toString();
        selected = targets(disks, system, all->isChecked());
        list->setPlainText(preview(disks, selected));
        const auto problem = selectionProblem(disks, selected, system);
        warning->setText(problem);
        warning->setVisible(!problem.isEmpty());
        apply->setEnabled(!selected.isEmpty() && problem.isEmpty());
    };
    connect(choose, qOverload<int>(&QComboBox::currentIndexChanged), &dialog, update);
    connect(all, &QCheckBox::toggled, &dialog, update);
    connect(actions, &QDialogButtonBox::accepted, &dialog, &QDialog::accept);
    connect(actions, &QDialogButtonBox::rejected, &dialog, &QDialog::reject);
    update();
    if (dialog.exec() != QDialog::Accepted || !apply->isEnabled()) return;

    QSignalBlocker blocker(systemDisk);
    previousSystem = choose->currentIndex();
    systemDisk->setCurrentIndex(previousSystem);
    for (auto* row : dataDisks) {
        QSignalBlocker quiet(row);
        row->setChecked(selected.contains(row->property("disk")));
    }
    selectionChanged();
}
