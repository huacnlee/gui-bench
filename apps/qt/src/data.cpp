#include "data.h"

#include <algorithm>
#include <cmath>
#include <numeric>

namespace data {

const std::array<quint32, 8> kAvatarColors = {0xf87171, 0xfb923c, 0xfbbf24, 0x34d399,
                                              0x22d3ee, 0x60a5fa, 0xa78bfa, 0xf472b6};
const std::array<const char *, 16> kFirstNames = {
    "Olivia", "Liam", "Emma", "Noah", "Ava", "Elias", "Mia", "Lucas",
    "Sofia", "Mateo", "Clara", "Jonas", "Lea", "Felix", "Hanna", "Theo"};
const std::array<const char *, 13> kLastNames = {
    "Schmidt", "Garcia", "Nguyen", "Okafor", "Rossi", "Kowalski", "Silva",
    "Tanaka", "Dubois", "Moreau", "Larsen", "Novak", "Petrov"};
const std::array<const char *, 9> kNavItems = {"Overview", "Orders", "Customers",
                                               "Products", "Analytics", "Reports",
                                               "Messages", "Settings", "Help"};
const std::array<const char *, 3> kSegments = {"Day", "Week", "Month"};
const std::array<const char *, 3> kMenuItems = {"Export CSV", "Export PDF", "Print"};
const std::array<const char *, 5> kColumns = {"ORDER", "CUSTOMER", "STATUS", "PROGRESS",
                                              "AMOUNT"};
const std::array<const char *, 12> kSentences = {
    "The export for last quarter is ready and I attached the summary to the ticket.",
    "Could you take another look at the numbers for the northern region before the call?",
    "We shipped the fix this morning.",
    "Refunds are up a little this week, mostly from one campaign that ran with the wrong price.",
    "Thanks, that works for me.",
    "I moved the review to Thursday so that everyone from the warehouse team can join us.",
    "The new dashboard loads much faster on the old laptops, which the support team noticed at "
    "once.",
    "Please confirm the address.",
    "Two orders are still waiting for the customs papers and should go out early next week.",
    "Let me know if anything is missing.",
    "Conversion went down after the redesign of the checkout, so we are testing the old layout "
    "again.",
    "Great work on the launch!",
};

const std::array<Kpi, kKpiCount> kKpis = {{
    {"Total revenue", "$84,254", "+12.4%", true, {14, 18, 16, 22, 20, 26, 24, 30, 28, 34, 38, 44}},
    {"Active users", "2,431", "+4.1%", true, {20, 22, 18, 24, 26, 22, 28, 30, 26, 32, 30, 34}},
    {"Conversion", "3.28%", "-0.6%", false, {36, 34, 38, 30, 32, 28, 30, 24, 26, 22, 20, 18}},
    {"Avg. order", "$94.12", "+1.9%", true, {24, 26, 22, 28, 24, 30, 28, 26, 32, 30, 34, 32}},
}};

const std::array<StatusInfo, 4> kStatuses = {{
    {"Paid", 0xdcfce7, 0x166534},
    {"Pending", 0xfef3c7, 0x92400e},
    {"Shipped", 0xdbeafe, 0x1e40af},
    {"Refunded", 0xfee2e2, 0x991b1b},
}};

/// The filter row of order `i`'s status: Paid, Refunded, Shipped, Pending repeating.
static constexpr std::array<int, 4> kOrderStatusRows = {0, 3, 2, 1};

QString page(int item)
{
    if (item == 0)
        return QStringLiteral("overview");
    if (item == kBadgeItem)
        return QStringLiteral("messages");
    return QStringLiteral("empty");
}

QString thousands(quint64 value)
{
    QString text = QString::number(value);
    for (qsizetype at = text.size() - 3; at > 0; at -= 3)
        text.insert(at, QLatin1Char(','));
    return text;
}

static QString pad2(quint64 n)
{
    return QStringLiteral("%1").arg(n, 2, 10, QLatin1Char('0'));
}

QString kpiValue(int k, quint64 tick)
{
    if (tick == 0)
        return QString::fromLatin1(kKpis[k].value);
    const quint64 step = (tick * 37 + quint64(k) * 11) % 97;
    switch (k) {
    case 0:
        return QStringLiteral("$") + thousands(84000 + step * 13);
    case 1:
        return thousands(2400 + step);
    case 2:
        return QStringLiteral("3.") + pad2(step) + QStringLiteral("%");
    default:
        return QStringLiteral("$%1.").arg(90 + step % 9) + pad2(step);
    }
}

double barHeight(int series, int i)
{
    static constexpr std::array<int, 12> wave = {0, 22, 48, 70, 88, 96, 90, 74, 52, 30, 12, 4};
    const double base = wave[(i + series * 3) % wave.size()];
    const double jitter = (i * 37 + series * 53) % 41;
    return 40.0 + base + jitter + 20.0 * series;
}

double previousHeight(int series, int i)
{
    // The spec computes in f32; the heights are whole numbers, so the product never sits on .5.
    return std::round(float(barHeight(series, (i + 5) % kChartBars)) * 0.8f);
}

QString Order::amount() const
{
    return QStringLiteral("$") + thousands(cents / 100) + QStringLiteral(".") + pad2(cents % 100);
}

QString Order::numberText() const
{
    return QStringLiteral("#") + QString::number(number);
}

quint64 cents(quint64 i)
{
    return ((i * 7919) % 500000) + 1000;
}

Order order(quint64 i)
{
    const QString first = QString::fromLatin1(kFirstNames[(i * 7) % kFirstNames.size()]);
    const QString last = QString::fromLatin1(kLastNames[(i * 5 + i / 3) % kLastNames.size()]);
    return Order{
        quint32(10200 + i),
        first + QLatin1Char(' ') + last,
        QString(first[0]) + last[0],
        kAvatarColors[(i * 5) % kAvatarColors.size()],
        kOrderStatusRows[i % 4],
        int((i * 37) % 101),
        cents(i),
    };
}

std::vector<Order> orders(int count)
{
    std::vector<Order> list;
    list.reserve(count);
    for (int i = 0; i < count; ++i)
        list.push_back(order(i));
    return list;
}

std::vector<quint32> listOrder(quint32 count, bool sorted)
{
    std::vector<quint32> indices(count);
    std::iota(indices.begin(), indices.end(), 0u);
    if (sorted)
        std::stable_sort(indices.begin(), indices.end(),
                         [](quint32 a, quint32 b) { return cents(a) > cents(b); });
    return indices;
}

bool visible(const Order &order, unsigned shown, const QString &search)
{
    return (shown & (1u << order.status))
           && (search.isEmpty() || order.customer.toLower().contains(search.toLower()));
}

Message message(quint64 i)
{
    const QString first = QString::fromLatin1(kFirstNames[(i * 3 + 1) % kFirstNames.size()]);
    const QString last = QString::fromLatin1(kLastNames[(i * 7 + 2) % kLastNames.size()]);
    QStringList body;
    for (quint64 k = 0; k <= i % 3; ++k)
        body << QString::fromLatin1(kSentences[(i * 5 + k * 7) % kSentences.size()]);
    return Message{
        first + QLatin1Char(' ') + last,
        QString(first[0]) + last[0],
        kAvatarColors[(i * 3) % kAvatarColors.size()],
        pad2(8 + (i / 6) % 10) + QLatin1Char(':') + pad2((i * 7) % 60),
        body.join(QLatin1Char(' ')),
    };
}

} // namespace data
