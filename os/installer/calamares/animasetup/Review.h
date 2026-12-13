#pragma once
#include <QJsonArray>
#include <QVariantList>
#include <QWidget>
#include <QString>

QWidget* installationReview(const QJsonArray& disks, const QVariantList& selected, const QString& keyboard);
// A collapsed toggle with the title; opening it shows the content.
QWidget* disclosure(const QString& title, QWidget* content, QWidget* parent);
