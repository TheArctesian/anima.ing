#pragma once
#include "ViewManager.h"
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
    explicit AnimaCompletion(QWidget* parent) : QWidget(parent) {
        auto* row=new QHBoxLayout(this); row->setContentsMargins(0,0,0,0); row->setSpacing(12);
        status=new QLabel(this); status->setWordWrap(true); status->setMaximumWidth(320); row->addWidget(status);
        // Shut down is the primary action: the USB drive comes out before the computer starts again.
        shutdown=new QPushButton(QIcon("@powerIcon@"),"Shut down",this); shutdown->setObjectName("animaShutDown"); shutdown->setDefault(true);
        restart=new QPushButton(QIcon("@restartIcon@"),"Restart",this); restart->setObjectName("animaRestart");
        row->addWidget(shutdown); row->addWidget(restart);
        deadline.setSingleShot(true);
        connect(&deadline,&QTimer::timeout,this,[this]{
            timedOut = true;
            process.kill();
            status->setText("The power request did not finish. Check recovery before retrying.");
            restart->setEnabled(true); shutdown->setEnabled(true);
        });
        connect(shutdown,&QPushButton::clicked,this,[this]{request("poweroff");});
        connect(restart,&QPushButton::clicked,this,[this]{request("reboot");});
        connect(&process,&QProcess::errorOccurred,this,[this]{failed();});
        connect(&process,qOverload<int,QProcess::ExitStatus>(&QProcess::finished),this,[this](int code,QProcess::ExitStatus state){
            deadline.stop();
            if (code!=0 || state!=QProcess::NormalExit) failed();
        });
    }
    void focusPrimary() { shutdown->setFocus(); }
};

inline void addCompletionActions(QWidget* navigation,QBoxLayout* layout,Calamares::ViewManager* views) {
    auto* back=navigation->findChild<QPushButton*>("view-button-back");
    auto* next=navigation->findChild<QPushButton*>("view-button-next");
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
