#pragma once
#include "ViewManager.h"
#include "JobQueue.h"
#include <QApplication>
#include <QDialog>
#include <QMessageBox>
#include <QPlainTextEdit>
#include "viewpages/ViewStep.h"
#include <QBoxLayout>
#include <QLabel>
#include <QProcess>
#include <QPushButton>
#include <QWidget>
#include <QTimer>

class AnimaCompletion : public QWidget {
    QPushButton* restart;
    QPushButton* shutdown;
    QLabel* status;
    QProcess process;
    QTimer deadline;
    bool timedOut = false;
    void request(const QString& action) {
        if (process.state()!=QProcess::NotRunning) { status->setText("The previous power request is still ending. Try again in a moment."); return; }
        timedOut = false;
        restart->setEnabled(false); shutdown->setEnabled(false);
        status->setText(action=="reboot" ? "Restarting…" : "Shutting down…");
        process.start("systemctl",{action});
        deadline.start(10000);
    }
    void failed() {
        deadline.stop();
        if (timedOut) return;
        status->setText("Power action failed. Open recovery to try again.");
        restart->setEnabled(true); shutdown->setEnabled(true);
    }
public:
    explicit AnimaCompletion(QWidget* parent, bool recovery = false) : QWidget(parent) {
        auto* row=new QHBoxLayout(this); row->setContentsMargins(0,0,0,0); row->setSpacing(12);
        status=new QLabel(this); status->setWordWrap(true); status->setMaximumWidth(320); row->addWidget(status);
        // Shut down is the primary action: the USB drive comes out before the computer starts again.
        shutdown=new QPushButton(QIcon("@powerIcon@"),"Shut down",this); shutdown->setObjectName("animaShutDown"); shutdown->setDefault(!recovery);
        restart=new QPushButton(QIcon("@restartIcon@"),"Restart",this); restart->setObjectName("animaRestart");
        row->addWidget(shutdown); row->addWidget(restart);
        deadline.setSingleShot(true);
        connect(&deadline,&QTimer::timeout,this,[this]{
            timedOut = true;
            process.kill();
            status->setText("The power request did not finish. Check recovery before retrying.");
            restart->setEnabled(true); shutdown->setEnabled(true);
        });
        if (recovery) {
            shutdown->setAutoDefault(false);
            restart->setAutoDefault(false);
        }
        connect(shutdown,&QPushButton::clicked,this,[this]{request("poweroff");});
        connect(restart,&QPushButton::clicked,this,[this,recovery]{
            if (recovery && QMessageBox::question(this, "Restart this computer?",
                    "Keep the installer USB connected and choose it in the UEFI boot menu. "
                    "You will need to select and approve drives again.",
                    QMessageBox::Cancel | QMessageBox::Yes, QMessageBox::Cancel) != QMessageBox::Yes) return;
            request("reboot");
        });
        connect(&process,&QProcess::errorOccurred,this,[this]{failed();});
        connect(&process,qOverload<int,QProcess::ExitStatus>(&QProcess::finished),this,[this](int code,QProcess::ExitStatus state){
            deadline.stop();
            if (code!=0 || state!=QProcess::NormalExit) failed();
        });
    }
    void focusPrimary() { shutdown->setFocus(); }
};

// Calamares can exit when its failure dialog closes. Offer recovery before
// that point, even when the Ready page never becomes visible.
inline void showInstallRecovery(QWidget* window, const QString& message, const QString& details) {
    auto* modal = QApplication::activeModalWidget();
    auto* dialog = new QDialog(modal ? modal : window);
    dialog->setAttribute(Qt::WA_DeleteOnClose);
    dialog->setWindowModality(Qt::ApplicationModal);
    dialog->setWindowTitle("Installation stopped");
    dialog->resize(580, 390);
    auto* box = new QVBoxLayout(dialog);
    auto* title = new QLabel("Installation stopped", dialog);
    title->setObjectName("animaDialogHeading");
    box->addWidget(title);
    auto* report = new QPlainTextEdit(dialog);
    report->setReadOnly(true);
    report->setAccessibleName("Installation diagnostics");
    report->setPlainText(message == "Installation stopped" ? details :
        "A setup step failed. Close this window to read the installer report.");
    box->addWidget(report, 1);
    auto* guidance = new QLabel("Keep the USB connected. Do not boot from a partly written drive. "
        "Check the drive connections and power. Restart and choose the USB in the UEFI boot menu. "
        "Use Rescan drives and check each serial number before you approve another erase.", dialog);
    guidance->setWordWrap(true);
    box->addWidget(guidance);
    auto* actions = new AnimaCompletion(dialog, true);
    box->addWidget(actions);
    auto* close = new QPushButton("Return to error report", dialog);
    close->setDefault(true);
    box->addWidget(close, 0, Qt::AlignRight);
    QObject::connect(close, &QPushButton::clicked, dialog, &QDialog::reject);
    dialog->show();
    close->setFocus();
}

inline void addCompletionActions(QWidget* navigation,QBoxLayout* layout,Calamares::ViewManager* views) {
    auto* back=navigation->findChild<QPushButton*>("view-button-back");
    auto* next=navigation->findChild<QPushButton*>("view-button-next");
    QObject::connect(Calamares::JobQueue::instance(), &Calamares::JobQueue::failed, navigation,
        [navigation](const QString& message, const QString& details) {
            showInstallRecovery(navigation->window(), message, details);
        }, Qt::QueuedConnection);
    auto* power=new AnimaCompletion(navigation); layout->addWidget(power);
    const auto update=[=]{
        auto* step=views->currentStep();
        const bool complete=step && step->widget() && step->widget()->property("animaCompletion").toBool();
        power->setVisible(complete);
        if (complete) power->focusPrimary();
        back->setVisible(!complete && views->backAndNextVisible());
        next->setVisible(!complete && views->backAndNextVisible());
    };
    QObject::connect(views,&Calamares::ViewManager::currentStepChanged,navigation,update);
    QObject::connect(views,&Calamares::ViewManager::backAndNextVisibleChanged,navigation,[update](bool){update();});
    update();
}
