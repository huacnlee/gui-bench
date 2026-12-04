// Drives both scenarios offscreen (`QT_QPA_PLATFORM=offscreen`) the way the runner's probes do:
// the pointer and clicks at the spec's window points, and the colors there afterwards. With
// `UI_TEST_SHOTS=<dir>` it also saves a screenshot of every state it checks.

#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQuickItem>
#include <QQuickWindow>
#include <QTest>
#include <QtQml/qqmlextensionplugin.h>

#include <cstdio>

#include "data.h"
#include "models.h"
#include "shadow.h"

Q_IMPORT_QML_PLUGIN(GuiBenchPlugin)

static int failures = 0;

class Probe
{
public:
    explicit Probe(const char *component, int rows)
    {
        Spec::s_rows = rows;
        m_engine.addImageProvider(QStringLiteral("shadow"), new ShadowProvider);
        m_engine.loadFromModule("GuiBench", component);
        m_window = qobject_cast<QQuickWindow *>(m_engine.rootObjects().value(0));
        if (!m_window) {
            std::fprintf(stderr, "FAIL: %s did not load\n", component);
            std::exit(1);
        }
        (void)QTest::qWaitForWindowExposed(m_window);
        settle();
    }

    QQuickWindow *window() const { return m_window; }

    void settle(int ms = 120) { QTest::qWait(ms); }

    void move(int x, int y)
    {
        QTest::mouseMove(m_window, QPoint(x, y));
        settle();
    }

    void click(int x, int y)
    {
        QTest::mouseMove(m_window, QPoint(x, y));
        QTest::mouseClick(m_window, Qt::LeftButton, {}, QPoint(x, y));
        settle();
    }

    /// Turns the wheel by `notches` (negative: down) at (x, y), one notch per frame.
    void wheel(int x, int y, int notches)
    {
        static ulong time = 1000;
        for (int k = 0; k < qAbs(notches); ++k) {
            QWheelEvent event(QPointF(x, y), m_window->mapToGlobal(QPointF(x, y)), QPoint(),
                              QPoint(0, notches < 0 ? -120 : 120), Qt::NoButton,
                              Qt::NoModifier, Qt::NoScrollPhase, false);
            event.setTimestamp(time += 16);
            QCoreApplication::sendEvent(m_window, &event);
            QTest::qWait(16);
        }
        settle(600);
    }

    void shot(const char *name)
    {
        m_image = m_window->grabWindow();
        const QByteArray dir = qgetenv("UI_TEST_SHOTS");
        if (!dir.isEmpty())
            m_image.save(QString::fromUtf8(dir) + QLatin1Char('/') + QLatin1String(name)
                         + QStringLiteral(".png"));
    }

    /// Checks the color at window point (x, y) of the last shot, each channel within `tolerance`
    /// (for points that a shadow tints).
    void expect(const char *what, int x, int y, quint32 want, int tolerance = 0)
    {
        const qreal scale = m_image.devicePixelRatio();
        const QRgb got = m_image.pixel(int(x * scale), int(y * scale)) & 0xffffff;
        const bool near = qAbs(qRed(got) - qRed(want)) <= tolerance
                          && qAbs(qGreen(got) - qGreen(want)) <= tolerance
                          && qAbs(qBlue(got) - qBlue(want)) <= tolerance;
        if (!near) {
            std::fprintf(stderr, "FAIL: %s at (%d, %d): got %06x, want %06x\n", what, x, y, got,
                         want);
            ++failures;
        }
    }

private:
    QQmlApplicationEngine m_engine;
    QQuickWindow *m_window = nullptr;
    QImage m_image;
};

static void check(bool ok, const char *what)
{
    if (!ok) {
        std::fprintf(stderr, "FAIL: %s\n", what);
        ++failures;
    }
}

static void app()
{
    Probe p("App", 30);
    check(p.window()->title() == QStringLiteral("gui-bench app"), "app title");
    check(p.window()->size() == QSize(1280, 800), "app size");
    p.shot("app");
    p.expect("active nav item", 200, 100, 0x1f2937);
    p.expect("plain nav item", 200, 144, 0x111827);
    p.expect("top bar rule", 400, 63, 0xe5e7eb);
    p.expect("search fill", 940, 20, 0xf9fafb);
    p.expect("search border", 676, 32, 0xd1d5db);
    p.expect("live switch off", 1010, 32, 0xd1d5db);
    p.expect("no spinner", 1052, 32, 0xffffff);
    p.expect("export button", 1104, 32, 0x4f46e5);
    p.expect("avatar", 1238, 32, 0xf59e0b);
    p.expect("first metric card", 270, 150, 0xffffff);
    p.expect("gap between metric cards", 508, 150, 0xf3f4f6, 8);
    p.expect("second metric card", 518, 150, 0xffffff);
    p.expect("chart card end", 906, 300, 0xf3f4f6, 12);
    p.expect("first bar", 296, 510, 0x6366f1);
    p.expect("grid line", 286, 300, 0xeef0f3);
    p.expect("selected segment", 700, 240, 0xffffff);
    p.expect("segment track", 800, 234, 0xf3f4f6);
    p.expect("checkbox", 943, 281, 0x4f46e5);
    p.expect("compare switch off", 1230, 426, 0xd1d5db);
    p.expect("reset button", 1030, 498, 0xffffff);
    p.expect("apply button", 1140, 498, 0x4f46e5);
    p.expect("orders header", 300, 560, 0xf9fafb);
    p.expect("header rule", 300, 595, 0xe5e7eb);
    p.expect("row 0 avatar", 408, 622, 0xf87171);
    p.expect("row 0 rule", 300, 647, 0xf3f4f6);
    p.expect("row 1 avatar", 408, 674, 0x60a5fa);
    p.expect("row 2 progress fill", 866, 726, 0x4f46e5);
    p.expect("user rule", 100, 720, 0x1f2937);

    p.move(200, 144);
    p.shot("hover-nav");
    p.expect("hovered nav item", 200, 144, 0x374151);
    p.move(700, 726);
    p.shot("hover-row");
    p.expect("hovered row", 360, 740, 0xeef2ff);
    p.expect("row above", 360, 690, 0xffffff);

    p.click(1148, 32);
    p.shot("menu");
    for (QObject *object : p.window()->findChildren<QObject *>()) {
        if (object->inherits("QQuickMenu")) {
            const QVariant type = object->property("popupType");
            // Popup.Item is 0: the menu is painted in the window, not in a surface of its own.
            std::printf("ui_test: the menu's popupType is %s\n",
                        type.isValid() ? qPrintable(type.toString()) : "(none, Qt < 6.8)");
            check(QGuiApplication::allWindows().size() == 1, "the menu opens in the window");
        }
    }
    p.expect("open menu", 1230, 66, 0xffffff);
    p.expect("menu border", 1259, 120, 0xe5e7eb);
    p.move(1150, 112);
    p.shot("menu-hover");
    p.expect("hovered menu item", 1110, 112, 0xf3f4f6);
    p.expect("plain menu item", 1110, 76, 0xffffff);
    p.click(1148, 32);
    p.shot("menu-closed-by-button");
    p.expect("menu closed by the button", 1230, 66, 0xf3f4f6, 6);
    p.click(1148, 32);
    p.click(1150, 76);
    p.shot("menu-closed-by-item");
    p.expect("menu closed by an item", 1230, 66, 0xf3f4f6, 6);

    p.click(996, 32);
    p.settle(400);
    p.shot("live");
    p.expect("live switch on", 980, 32, 0x4f46e5);
    p.expect("spinner", 1052, 32, 0x4f46e5);
    p.click(996, 32);
    p.shot("live-off");
    p.expect("spinner hidden", 1052, 32, 0xffffff);

    p.click(1200, 574);
    p.shot("sorted");
    p.expect("largest amount first", 408, 622, 0xfb923c);
    p.click(1200, 574);
    p.shot("unsorted");
    p.expect("data order back", 408, 622, 0xf87171);

    p.click(949, 384);
    p.shot("refunded-hidden");
    p.expect("unchecked box", 949, 380, 0xffffff);
    p.expect("order 1 hidden", 408, 674, 0xfbbf24);
    p.click(1216, 426);
    p.click(786, 248);
    p.shot("compare");
    p.expect("compare switch on", 1204, 426, 0x4f46e5);
    p.expect("previous bar", 289, 510, 0xc7d2fe);
    p.expect("current bar", 300, 510, 0x6366f1);
    p.expect("second segment", 760, 240, 0xffffff);
    p.click(1074, 498);
    p.shot("reset");
    p.expect("box checked again", 949, 380, 0x4f46e5);
    p.expect("order 1 back", 408, 674, 0x60a5fa);
    p.expect("compare off again", 1230, 426, 0xd1d5db);
    p.expect("first segment again", 700, 240, 0xffffff);

    p.click(800, 32);
    for (int k = 0; k < 3; ++k)
        QTest::keyClick(p.window(), Qt::Key_Z);
    p.settle();
    p.shot("search");
    p.expect("every order hidden", 408, 622, 0xf3f4f6);
    p.click(1074, 498);
    p.shot("search-reset");
    p.expect("search cleared", 408, 622, 0xf87171);

    p.wheel(700, 400, -3);
    p.shot("scrolled");
    p.expect("content scrolled", 408, 622, 0xffffff);
    p.wheel(700, 400, 30);

    p.click(100, 364);
    p.shot("messages");
    p.expect("messages nav active", 170, 364, 0x1f2937);
    p.expect("first message avatar", 288, 122, 0xf87171);
    p.expect("first message card", 600, 92, 0xffffff);

    p.click(100, 188);
    p.shot("empty");
    p.expect("empty page", 600, 300, 0xf3f4f6);

    p.click(100, 100);
    p.shot("overview-again");
    p.expect("overview again", 408, 622, 0xf87171);
}

static int delegates(QQuickItem *item)
{
    for (QQuickItem *child : item->childItems()) {
        if (QByteArray(child->metaObject()->className()).contains("ListView")) {
            const auto *content = child->property("contentItem").value<QQuickItem *>();
            return content ? int(content->childItems().size()) : -1;
        }
    }
    return -1;
}

static void list()
{
    Probe p("OrderList", 1000000);
    check(p.window()->title() == QStringLiteral("gui-bench list"), "list title");
    p.shot("list");
    p.expect("list header", 300, 20, 0xf9fafb);
    p.expect("list header rule", 300, 43, 0xe5e7eb);
    p.expect("list row 0 avatar", 144, 70, 0xf87171);
    p.expect("list row 1 avatar", 144, 122, 0x60a5fa);
    const int made = delegates(p.window()->contentItem());
    std::printf("ui_test: the list made %d rows of 1,000,000\n", made);
    check(made > 0 && made < 40, "the list makes only the rows in and near the window");

    p.move(600, 148);
    p.shot("list-hover");
    p.expect("hovered list row", 300, 148, 0xeef2ff);

    p.click(1200, 22);
    p.shot("list-sorted");
    const quint32 first = data::listOrder(1000000, true)[0];
    p.expect("list sorted", 144, 70, data::order(first).avatar);

    p.wheel(600, 400, -10);
    p.shot("list-scrolled");
    check(delegates(p.window()->contentItem()) < 40, "the list still makes few rows");
}

int main(int argc, char **argv)
{
    QGuiApplication application(argc, argv);
    app();
    list();
    if (failures == 0)
        std::puts("ui_test: all checks passed");
    return failures == 0 ? 0 : 1;
}
