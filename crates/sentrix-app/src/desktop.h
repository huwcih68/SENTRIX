#pragma once
#include <QAbstractTableModel>
#include <QStandardItemModel>
#include <QGuiApplication>
#include <QClipboard>
#include <QUrl>
#include <QQuickWindow>

int run_desktop(bool smoke, const QString &shots);
class PacketModel final : public QAbstractTableModel {
    Q_OBJECT
    int rows = 0;
public:
    QStandardItemModel tree;
    QString screenshotDir;
    Q_INVOKABLE bool snapshot(QQuickWindow *window,int page) {
        if(!window||screenshotDir.isEmpty()||page<0||page>99) return false;
        return window->grabWindow().save(screenshotDir+QString("/page-%1.png").arg(page,2,10,QChar('0')));
    }
    int rowCount(const QModelIndex &p = {}) const override { return p.isValid()?0:rows; }
    int columnCount(const QModelIndex &p = {}) const override { return p.isValid()?0:12; }
    QVariant data(const QModelIndex &,int role) const override;
    QVariant headerData(int section, Qt::Orientation orientation,int role) const override;
    Q_INVOKABLE void refresh(int count) { beginResetModel(); rows=count; endResetModel(); }
    Q_INVOKABLE void fields(const QVariantList &layers);
    Q_INVOKABLE void copy(const QString &s) { QGuiApplication::clipboard()->setText(s); }
    Q_INVOKABLE QString local(const QUrl &u) const { return u.isLocalFile() && u.host().isEmpty()?u.toLocalFile():QString(); }
};
