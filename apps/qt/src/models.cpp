#include "models.h"

// `invalidateFilter` is what Qt 6.5 has; Qt 6.10 adds `beginFilterChange` in its place.
QT_WARNING_DISABLE_DEPRECATED

int Spec::s_rows = 100;

static QStringList strings(const auto &array)
{
    QStringList list;
    for (const char *text : array)
        list << QString::fromLatin1(text);
    return list;
}

static QColor rgb(quint32 value)
{
    return QColor::fromRgb(QRgb(0xff000000u | value));
}

QStringList Spec::navItems() const { return strings(data::kNavItems); }
QStringList Spec::segments() const { return strings(data::kSegments); }
QStringList Spec::menuItems() const { return strings(data::kMenuItems); }
QStringList Spec::columns() const { return strings(data::kColumns); }

QVariantList Spec::kpis() const
{
    QVariantList list;
    for (const data::Kpi &kpi : data::kKpis) {
        QVariantList spark;
        for (int h : kpi.spark)
            spark << h;
        list << QVariantMap{
            {QStringLiteral("label"), QString::fromLatin1(kpi.label)},
            {QStringLiteral("delta"), QString::fromLatin1(kpi.delta)},
            {QStringLiteral("up"), kpi.up},
            {QStringLiteral("spark"), spark},
        };
    }
    return list;
}

QVariantList Spec::statuses() const
{
    QVariantList list;
    for (const data::StatusInfo &status : data::kStatuses)
        list << QString::fromLatin1(status.label);
    return list;
}

// ---- Orders ----------------------------------------------------------------------------------

QHash<int, QByteArray> orderRoleNames()
{
    return {
        {NumberRole, "number"},
        {CustomerRole, "customer"},
        {InitialsRole, "initials"},
        {AvatarRole, "avatar"},
        {StatusLabelRole, "statusLabel"},
        {StatusBackgroundRole, "statusBackground"},
        {StatusColorRole, "statusColor"},
        {ProgressRole, "progress"},
        {AmountRole, "amount"},
        {CentsRole, "cents"},
    };
}

QVariant orderData(const data::Order &order, int role)
{
    const data::StatusInfo &status = data::kStatuses[order.status];
    switch (role) {
    case NumberRole:
        return order.numberText();
    case CustomerRole:
        return order.customer;
    case InitialsRole:
        return order.initials;
    case AvatarRole:
        return rgb(order.avatar);
    case StatusLabelRole:
        return QString::fromLatin1(status.label);
    case StatusBackgroundRole:
        return rgb(status.background);
    case StatusColorRole:
        return rgb(status.color);
    case ProgressRole:
        return order.progress;
    case AmountRole:
        return order.amount();
    case CentsRole:
        return QVariant::fromValue<qulonglong>(order.cents);
    }
    return {};
}

void OrdersModel::setCount(int count)
{
    if (count == this->count())
        return;
    beginResetModel();
    m_orders = data::orders(count);
    endResetModel();
    emit countChanged();
}

int OrdersModel::rowCount(const QModelIndex &parent) const
{
    return parent.isValid() ? 0 : count();
}

QVariant OrdersModel::data(const QModelIndex &index, int role) const
{
    if (!checkIndex(index, CheckIndexOption::IndexIsValid))
        return {};
    return orderData(m_orders[index.row()], role);
}

OrderFilter::OrderFilter(QObject *parent) : QSortFilterProxyModel(parent)
{
    setSortRole(CentsRole);
}

void OrderFilter::setSearch(const QString &search)
{
    if (search == m_search)
        return;
    m_search = search;
    invalidateFilter();
    emit searchChanged();
}

void OrderFilter::setShown(int shown)
{
    if (unsigned(shown) == m_shown)
        return;
    m_shown = unsigned(shown);
    invalidateFilter();
    emit shownChanged();
}

void OrderFilter::setSorted(bool sorted)
{
    if (sorted == m_sorted)
        return;
    m_sorted = sorted;
    // Column -1 in ascending order gives back the order of the source model.
    if (sorted)
        sort(0, Qt::DescendingOrder);
    else
        sort(-1, Qt::AscendingOrder);
    emit sortedChanged();
}

bool OrderFilter::filterAcceptsRow(int sourceRow, const QModelIndex &) const
{
    const auto *orders = qobject_cast<const OrdersModel *>(sourceModel());
    return orders && data::visible(orders->orderAt(sourceRow), m_shown, m_search);
}

// ---- List ------------------------------------------------------------------------------------

void OrderListModel::setCount(int count)
{
    if (count == this->count())
        return;
    beginResetModel();
    m_indices = data::listOrder(quint32(count), m_sorted);
    endResetModel();
    emit countChanged();
}

void OrderListModel::setSorted(bool sorted)
{
    if (sorted == m_sorted)
        return;
    m_sorted = sorted;
    beginResetModel();
    m_indices = data::listOrder(quint32(m_indices.size()), sorted);
    endResetModel();
    emit sortedChanged();
}

int OrderListModel::rowCount(const QModelIndex &parent) const
{
    return parent.isValid() ? 0 : count();
}

QVariant OrderListModel::data(const QModelIndex &index, int role) const
{
    if (!checkIndex(index, CheckIndexOption::IndexIsValid))
        return {};
    return orderData(data::order(m_indices[index.row()]), role);
}

// ---- Messages --------------------------------------------------------------------------------

void MessagesModel::setCount(int count)
{
    if (count == this->count())
        return;
    beginResetModel();
    m_messages.clear();
    m_messages.reserve(count);
    for (int i = 0; i < count; ++i)
        m_messages.push_back(data::message(i));
    endResetModel();
    emit countChanged();
}

int MessagesModel::rowCount(const QModelIndex &parent) const
{
    return parent.isValid() ? 0 : count();
}

QVariant MessagesModel::data(const QModelIndex &index, int role) const
{
    if (!checkIndex(index, CheckIndexOption::IndexIsValid))
        return {};
    const data::Message &m = m_messages[index.row()];
    switch (role) {
    case AuthorRole:
        return m.author;
    case InitialsRole:
        return m.initials;
    case AvatarRole:
        return rgb(m.avatar);
    case TimeRole:
        return m.time;
    case BodyRole:
        return m.body;
    }
    return {};
}

QHash<int, QByteArray> MessagesModel::roleNames() const
{
    return {
        {AuthorRole, "author"},
        {InitialsRole, "initials"},
        {AvatarRole, "avatar"},
        {TimeRole, "time"},
        {BodyRole, "body"},
    };
}
