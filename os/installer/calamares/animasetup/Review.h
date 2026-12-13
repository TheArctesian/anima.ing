#pragma once
#include <QJsonArray>
#include <QJsonObject>
#include <QVariantList>
#include <QWidget>
#include <QString>

QWidget* installationReview(const QJsonArray& disks, const QVariantList& selected, const QString& keyboard);
// The USB drive or disc that holds this installer (its volume label is ANIMA_INSTALL).
bool installerMedium(const QJsonObject& disk);
// A collapsed toggle with the title; opening it shows the content.
QWidget* disclosure(const QString& title, QWidget* content, QWidget* parent);
