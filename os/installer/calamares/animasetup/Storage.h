#pragma once
#include <QJsonArray>
#include <QJsonObject>
#include <QVariantList>

inline QString storageHints(const QJsonObject& disk) {
    QStringList hints;
    for (const auto& hint : disk["detected"].toArray()) hints << hint.toString();
    return hints.join(", ");
}
QString diskText(const QJsonObject& disk);
QString selectionProblem(const QJsonArray& disks, const QVariantList& selected, const QString& system);
