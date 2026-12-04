// The C++ side of the QML module: the spec's constants and functions as a singleton, and the
// item models that QML's Repeater and ListView show.

#pragma once

#include <QAbstractListModel>
#include <QColor>
#include <QObject>
#include <QSortFilterProxyModel>
#include <QVariantList>
#include <QtQml/qqmlregistration.h>

#include <vector>

#include "data.h"

/// The spec's texts, tables and functions, and the row count of the command line.
class Spec : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(int rows READ rows CONSTANT)
    Q_PROPERTY(QStringList navItems READ navItems CONSTANT)
    Q_PROPERTY(QStringList segments READ segments CONSTANT)
    Q_PROPERTY(QStringList menuItems READ menuItems CONSTANT)
    Q_PROPERTY(QStringList columns READ columns CONSTANT)
    Q_PROPERTY(QVariantList kpis READ kpis CONSTANT)
    Q_PROPERTY(QVariantList statuses READ statuses CONSTANT)
    Q_PROPERTY(int badgeItem READ badgeItem CONSTANT)
    Q_PROPERTY(int badgeCount READ badgeCount CONSTANT)
    Q_PROPERTY(int chartBars READ chartBars CONSTANT)
    Q_PROPERTY(int liveIntervalMs READ liveIntervalMs CONSTANT)

public:
    explicit Spec(QObject *parent = nullptr) : QObject(parent) {}

    /// The `--rows` count; set by `main` before the engine loads.
    static int s_rows;

    int rows() const { return s_rows; }
    QStringList navItems() const;
    QStringList segments() const;
    QStringList menuItems() const;
    QStringList columns() const;
    QVariantList kpis() const;
    QVariantList statuses() const;
    int badgeItem() const { return data::kBadgeItem; }
    int badgeCount() const { return data::kBadgeCount; }
    int chartBars() const { return data::kChartBars; }
    int liveIntervalMs() const { return data::kLiveIntervalMs; }

    Q_INVOKABLE QString page(int item) const { return data::page(item); }
    Q_INVOKABLE QString kpiValue(int k, double tick) const { return data::kpiValue(k, quint64(tick)); }
    Q_INVOKABLE double barHeight(int series, int i) const { return data::barHeight(series, i); }
    Q_INVOKABLE double previousHeight(int series, int i) const { return data::previousHeight(series, i); }
};

/// The roles of an order row, shared by the table and the list.
enum OrderRole {
    NumberRole = Qt::UserRole + 1,
    CustomerRole,
    InitialsRole,
    AvatarRole,
    StatusLabelRole,
    StatusBackgroundRole,
    StatusColorRole,
    ProgressRole,
    AmountRole,
    CentsRole,
};
QHash<int, QByteArray> orderRoleNames();
QVariant orderData(const data::Order &order, int role);

/// The orders of the table, `count` of them, in the order of the data.
class OrdersModel : public QAbstractListModel
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(int count READ count WRITE setCount NOTIFY countChanged)

public:
    using QAbstractListModel::QAbstractListModel;

    int count() const { return int(m_orders.size()); }
    void setCount(int count);
    const data::Order &orderAt(int row) const { return m_orders[row]; }

    int rowCount(const QModelIndex &parent = {}) const override;
    QVariant data(const QModelIndex &index, int role) const override;
    QHash<int, QByteArray> roleNames() const override { return orderRoleNames(); }

signals:
    void countChanged();

private:
    std::vector<data::Order> m_orders;
};

/// The orders the table shows: those that pass the status filter and the search, by amount
/// (largest first) while `sorted`.
class OrderFilter : public QSortFilterProxyModel
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(QString search READ search WRITE setSearch NOTIFY searchChanged)
    Q_PROPERTY(int shown READ shown WRITE setShown NOTIFY shownChanged)
    Q_PROPERTY(bool sorted READ sorted WRITE setSorted NOTIFY sortedChanged)

public:
    explicit OrderFilter(QObject *parent = nullptr);

    QString search() const { return m_search; }
    void setSearch(const QString &search);
    /// Bit k is set while the status of filter row k is shown.
    int shown() const { return int(m_shown); }
    void setShown(int shown);
    bool sorted() const { return m_sorted; }
    void setSorted(bool sorted);

signals:
    void searchChanged();
    void shownChanged();
    void sortedChanged();

protected:
    bool filterAcceptsRow(int sourceRow, const QModelIndex &sourceParent) const override;

private:
    QString m_search;
    unsigned m_shown = 0xf;
    bool m_sorted = false;
};

/// The rows of the list scenario: `count` orders, made when a row asks for them.
class OrderListModel : public QAbstractListModel
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(int count READ count WRITE setCount NOTIFY countChanged)
    Q_PROPERTY(bool sorted READ sorted WRITE setSorted NOTIFY sortedChanged)

public:
    using QAbstractListModel::QAbstractListModel;

    int count() const { return int(m_indices.size()); }
    void setCount(int count);
    bool sorted() const { return m_sorted; }
    void setSorted(bool sorted);

    int rowCount(const QModelIndex &parent = {}) const override;
    QVariant data(const QModelIndex &index, int role) const override;
    QHash<int, QByteArray> roleNames() const override { return orderRoleNames(); }

signals:
    void countChanged();
    void sortedChanged();

private:
    std::vector<quint32> m_indices;
    bool m_sorted = false;
};

/// The messages of the feed, `count` of them.
class MessagesModel : public QAbstractListModel
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(int count READ count WRITE setCount NOTIFY countChanged)

public:
    using QAbstractListModel::QAbstractListModel;

    enum Role { AuthorRole = Qt::UserRole + 1, InitialsRole, AvatarRole, TimeRole, BodyRole };

    int count() const { return int(m_messages.size()); }
    void setCount(int count);

    int rowCount(const QModelIndex &parent = {}) const override;
    QVariant data(const QModelIndex &index, int role) const override;
    QHash<int, QByteArray> roleNames() const override;

signals:
    void countChanged();

private:
    std::vector<data::Message> m_messages;
};
