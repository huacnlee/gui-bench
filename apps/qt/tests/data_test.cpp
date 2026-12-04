// Checks the C++ port of the spec's data against values of `apps/shared/dashboard.rs` and the
// command line against `apps/shared/cli.rs`.

#include "cli.h"
#include "data.h"

#include <cstdio>
#include <string>

static int failures = 0;

static void check(bool ok, const char *what)
{
    if (!ok) {
        std::fprintf(stderr, "FAIL: %s\n", what);
        ++failures;
    }
}

static void same(const QString &got, const char *want, const char *what)
{
    if (got != QString::fromUtf8(want)) {
        std::fprintf(stderr, "FAIL: %s: got `%s`, want `%s`\n", what, qPrintable(got), want);
        ++failures;
    }
}

static std::optional<cli::Scenario> run(std::vector<std::string> args)
{
    std::string error;
    return cli::parse(args, &error);
}

int main()
{
    using namespace data;
    same(order(1).numberText(), "#10201", "order 1 number");
    check(order(1).status == 3, "order 1 is refunded");
    same(order(0).amount(), "$10.00", "order 0 amount");
    same(order(130).amount(), "$304.70", "order 130 amount");
    same(order(63).amount(), "$4,998.97", "order 63 amount");
    same(order(0).customer, "Olivia Schmidt", "order 0 customer");
    same(order(5).customer, "Noah Schmidt", "order 5 customer");
    same(order(5).initials, "NS", "order 5 initials");
    check(order(7).progress == 57, "order 7 progress");

    same(kpiValue(0, 1), "$84,481", "kpi 0 tick 1");
    same(kpiValue(1, 0), "2,431", "kpi 1 tick 0");
    same(kpiValue(2, 3), "3.36%", "kpi 2 tick 3");
    same(kpiValue(3, 2), "$91.10", "kpi 3 tick 2");
    same(thousands(1234567), "1,234,567", "thousands");

    check(barHeight(0, 0) == 40 + 0 + 0, "bar 0 0");
    check(barHeight(1, 2) == 160, "bar 1 2");
    check(previousHeight(0, 0) == 126, "previous 0 0");
    for (int s = 0; s < 3; ++s)
        for (int i = 0; i < kChartBars; ++i)
            check(barHeight(s, i) >= 40 && barHeight(s, i) <= 228 && previousHeight(s, i) <= 228,
                  "bars fit the plot");

    same(message(0).time, "08:00", "message 0 time");
    same(message(2).body.section(QStringLiteral(". "), 0, 0) + ".",
         kSentences[10], "message 2 first sentence");
    check(message(2).body.count(QStringLiteral(". ")) == 2, "message 2 has three sentences");
    same(message(0).author, "Liam Nguyen", "message 0 author");
    same(page(6), "messages", "page 6");
    same(page(3), "empty", "page 3");

    const auto sorted = listOrder(200, true);
    for (size_t k = 1; k < sorted.size(); ++k)
        check(cents(sorted[k - 1]) >= cents(sorted[k]), "the list sorts by amount");
    check(listOrder(3, false) == std::vector<quint32>{0, 1, 2}, "the list keeps the data order");

    check(visible(order(1), 0xf, QString()), "visible");
    check(!visible(order(1), 0x7, QString()), "hidden by status");
    check(visible(order(1), 0xf, order(1).customer.toUpper().left(3)), "search ignores case");
    check(!visible(order(1), 0xf, QStringLiteral("zzz")), "search hides");

    check(run({}).has_value() && run({})->count == 100, "cli default");
    const auto list = run({"--scenario", "list", "--rows", "10000"});
    check(list && list->kind == cli::Kind::List && list->count == 10000, "cli list");
    const auto app = run({"--scenario=app", "--rows=30"});
    check(app && app->kind == cli::Kind::App && app->count == 30, "cli inline");
    check(!run({"--rows"}), "cli missing value");
    check(!run({"--rows", "x"}), "cli bad number");
    check(!run({"--scenario", "menu"}), "cli unknown scenario");
    check(!run({"-v"}), "cli unknown argument");

    if (failures == 0)
        std::puts("data_test: all checks passed");
    return failures == 0 ? 0 : 1;
}
