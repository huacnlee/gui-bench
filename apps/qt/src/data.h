// The data of the spec (`apps/shared/dashboard.rs`), ported to C++: every text and number equals
// the one the Rust functions give. Statuses are numbered by their filter row (`Status::ALL`):
// Paid 0, Pending 1, Shipped 2, Refunded 3.

#pragma once

#include <QString>
#include <QStringList>
#include <QtGlobal>

#include <array>
#include <vector>

namespace data {

inline constexpr int kChartBars = 24;
inline constexpr int kKpiCount = 4;
inline constexpr int kSparkBars = 12;
inline constexpr int kBadgeItem = 6;
inline constexpr int kBadgeCount = 3;
inline constexpr int kLiveIntervalMs = 100;

extern const std::array<quint32, 8> kAvatarColors;
extern const std::array<const char *, 16> kFirstNames;
extern const std::array<const char *, 13> kLastNames;
extern const std::array<const char *, 9> kNavItems;
extern const std::array<const char *, 3> kSegments;
extern const std::array<const char *, 3> kMenuItems;
extern const std::array<const char *, 5> kColumns;
extern const std::array<const char *, 12> kSentences;

struct Kpi {
    const char *label;
    const char *value;
    const char *delta;
    bool up;
    std::array<int, kSparkBars> spark;
};
extern const std::array<Kpi, kKpiCount> kKpis;

struct StatusInfo {
    const char *label;
    quint32 background;
    quint32 color;
};
/// The statuses in the order of the filter checkboxes.
extern const std::array<StatusInfo, 4> kStatuses;

/// What the content shows for nav item `item`: "overview", "messages" or "empty".
QString page(int item);

/// A number with a comma between every three digits.
QString thousands(quint64 value);

/// The value text of metric card `k` at live tick `tick` (0 = the startup value).
QString kpiValue(int k, quint64 tick);

/// The height in px of chart bar `i` of series `series`.
double barHeight(int series, int i);
/// The height in px of chart bar `i` of the previous period of series `series`.
double previousHeight(int series, int i);

struct Order {
    quint32 number;
    QString customer;
    QString initials;
    quint32 avatar;
    int status; // the filter row
    int progress;
    quint64 cents;

    QString amount() const;
    QString numberText() const;
};

quint64 cents(quint64 i);
Order order(quint64 i);
std::vector<Order> orders(int count);
/// The indices of the list rows: by amount, largest first, when `sorted`.
std::vector<quint32> listOrder(quint32 count, bool sorted);
/// True when the order passes the status filter (`shown` bit k for filter row k) and the search.
bool visible(const Order &order, unsigned shown, const QString &search);

struct Message {
    QString author;
    QString initials;
    quint32 avatar;
    QString time;
    QString body;
};
Message message(quint64 i);

} // namespace data
