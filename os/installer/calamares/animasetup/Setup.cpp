#include "Setup.h"
#include "Review.h"
#include <QJsonDocument>
#include "GlobalStorage.h"
#include "JobQueue.h"
#include "ViewManager.h"
#include <QPushButton>
#include <QProcess>
#include <QFile>
#include <QScrollArea>
#include <QApplication>
#include <QStyle>

QLabel* description(const QString& text, QWidget* parent) {
    auto* label = new QLabel(text, parent);
    label->setWordWrap(true);
    label->setTextFormat(Qt::PlainText);
    return label;
}
static QPushButton* nextButton(QWidget* page) { return page->window()->findChild<QPushButton*>("view-button-next"); }
// The footer button that starts the installation looks destructive while the Review step is shown.
static void markErase(QWidget* page, bool erase) {
    auto* next = nextButton(page);
    if (!next) return;
    next->setProperty("animaErase", erase);
    next->style()->unpolish(next); next->style()->polish(next);
}
Setup::Setup(QObject* parent) : Calamares::ViewStep(parent) {
    connect(Calamares::JobQueue::instance(), &Calamares::JobQueue::failed, this, [this] { failed = true; });
}
QString Setup::prettyName() const { return mode; }
bool Setup::isNextEnabled() const {
    if (mode == "Ready") return false;
    if (mode == "Storage") {
        return systemDisk && systemDisk->currentIndex() > 0 && selectionWarning && selectionWarning->text().isEmpty();
    }
    if (mode == "Review") {
        const auto selected = Calamares::JobQueue::instance()->globalStorage()->value("animaSelectedDisks").toList();
        return confirmation && confirmation->isEnabled() && confirmation->isChecked() && selected == reviewSelection;
    }
    return true;
}
void Setup::setConfigurationMap(const QVariantMap& config) {
    mode = config.value("page").toString();
    if (mode == "Welcome") {
        page = heroPage("Install ANIMA OS", "A home for your applications and agents.");
        return;
    }
    if (mode == "Network") { page = networkPage(); return; }
    if (mode == "Ready") {
        page = heroPage("Installation complete", "Shut down, remove the USB drive, then turn the computer on. Unlock with the owner password you chose, then sign in to connect this computer to your Anima apps.");
        page->setProperty("animaCompletion",true);
        return;
    }
    page = new QWidget;
    layout = new QVBoxLayout(page);
    layout->setContentsMargins(32, 28, 32, 24);
    auto* title = description(mode == "Review" ? "Review installation" : "Storage", page);
    title->setObjectName("animaHeading"); layout->addWidget(title);
    if (mode == "Storage") storage();
    if (mode == "Review") {
        review = new QScrollArea(page); review->setWidgetResizable(true);
        review->setFrameShape(QFrame::NoFrame); review->setHorizontalScrollBarPolicy(Qt::ScrollBarAlwaysOff);
        layout->addWidget(review);
        auto* gs = Calamares::JobQueue::instance()->globalStorage();
        // GlobalStorage emits changed while holding its write lock.
        connect(gs, &Calamares::GlobalStorage::changed, this, [this,gs] {
            if (confirmation && confirmation->isEnabled() && gs->value("animaSelectedDisks").toList() != reviewSelection) {
                confirmation->setChecked(false); confirmation->setEnabled(false); gs->remove("animaAuthorizedDisks");
            }
        }, Qt::QueuedConnection);
        // ViewManager names the footer button after onActivate; this runs after the window's own label slot.
        connect(Calamares::ViewManager::instance(), &Calamares::ViewManager::nextLabelChanged, this, [this] {
            auto* next = nextButton(page);
            if (next && Calamares::ViewManager::instance()->currentStep() == this)
                next->setText(reviewSelection.size() == 1 ? "Erase disk and install" : "Erase disks and install");
        });
    }
}
void Setup::onActivate() {
    if (mode == "Welcome" && nextButton(page)) nextButton(page)->setFocus();
    if (mode == "Review") { refreshReview(); markErase(page, true); }
    if (mode == "Ready" && failed) {
        for (auto* label : page->findChildren<QLabel*>())
            label->setText(label->objectName() == "animaHeading" ? "Installation failed" : "Keep the USB connected. Restart and choose the USB in the UEFI boot menu. Review all drives before retrying. For diagnostics, press Ctrl+Alt+F2 and run journalctl -b -t anima-install.");
    }
    emit nextStatusChanged(isNextEnabled());
}
void Setup::onLeave() {
    if (mode == "Review") markErase(page, false);
    if (mode == "Review" && isNextEnabled()) {
        auto* gs = Calamares::JobQueue::instance()->globalStorage();
        gs->insert("animaAuthorizedDisks", gs->value("animaSelectedDisks"));
    }
}
void Setup::refreshReview() {
    auto* gs = Calamares::JobQueue::instance()->globalStorage();
    if (confirmation) confirmation->setChecked(false);
    reviewSelection = gs->value("animaSelectedDisks").toList(); gs->remove("animaAuthorizedDisks");
    QFile file("/run/anima-installer-disks.json"); disks = {};
    if (file.open(QIODevice::ReadOnly)) disks = QJsonDocument::fromJson(file.readAll()).array();
    auto* content = installationReview(disks,reviewSelection,gs->value("keyboardLayout").toString());
    const bool one = reviewSelection.size() == 1;
    confirmation = new QCheckBox(one ? "I authorize erasing this disk." : "I authorize erasing these disks.", content);
    confirmation->setAccessibleName(one ? "I authorize erasing the selected disk shown above." : "I authorize erasing every selected disk shown above.");
    confirmation->setEnabled(!reviewSelection.isEmpty()); content->layout()->addWidget(confirmation);
    connect(confirmation, &QCheckBox::toggled, this, [this] { emit nextStatusChanged(isNextEnabled()); });
    review->setWidget(content);
}
CALAMARES_PLUGIN_FACTORY_DEFINITION(SetupFactory, registerPlugin<Setup>();)
