// Qt Quick under gui-bench: one window per run that shows the scenario the command line names.
// The views are QML (`qml/`), the data and its models C++ (`data.cpp`, `models.cpp`).

#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QtQml/qqmlextensionplugin.h>

#include "cli.h"
#include "models.h"
#include "shadow.h"

Q_IMPORT_QML_PLUGIN(GuiBenchPlugin)

static const char *const kName = "qt-bench";

int main(int argc, char **argv)
{
    // Read before Qt sees the arguments, so that Qt takes none of them.
    const cli::Scenario scenario = cli::fromArgs(kName, argc, argv);
    Spec::s_rows = int(qMin<unsigned long long>(scenario.count, INT_MAX));

    QGuiApplication app(argc, argv);
    QGuiApplication::setApplicationName(QStringLiteral("gui-bench"));
    // The Wayland app id.
    QGuiApplication::setDesktopFileName(QStringLiteral("gui-bench.qt"));

    QQmlApplicationEngine engine;
    engine.addImageProvider(QStringLiteral("shadow"), new ShadowProvider);
    QObject::connect(
        &engine, &QQmlApplicationEngine::objectCreationFailed, &app,
        [] { QCoreApplication::exit(1); }, Qt::QueuedConnection);
    engine.loadFromModule("GuiBench", scenario.kind == cli::Kind::App ? "App" : "OrderList");
    return app.exec();
}
