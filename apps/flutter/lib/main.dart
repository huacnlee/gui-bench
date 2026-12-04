// gui-bench in Flutter: `--scenario app|list` (default app) and `--rows N` (default 100), as
// `apps/shared/cli.rs` reads them. The GTK runner (`linux/runner/my_application.cc`) forwards
// argv to `main` and sets the window title and size; bad arguments exit with status 2 here,
// before the first frame, so no window appears.

import 'dart:io';

import 'package:material_ui/material_ui.dart';

import 'app.dart';
import 'list.dart';
import 'style.dart';

const _usage = '[--scenario app|list] [--rows N]';

class Scenario {
  const Scenario(this.list, this.count);
  final bool list;
  final int count;

  @override
  String toString() =>
      list ? 'List { count: $count }' : 'App { count: $count }';
}

Never _fail(String message) {
  stderr.writeln('flutter-bench: $message');
  stderr.writeln('usage: flutter-bench $_usage');
  exit(2);
}

/// Reads the scenario from the arguments, the way `cli::parse` does.
Scenario parseArgs(List<String> args) {
  var scenario = 'app';
  var count = 100;
  for (var i = 0; i < args.length; i++) {
    final argument = args[i];
    final eq = argument.indexOf('=');
    final option = eq < 0 ? argument : argument.substring(0, eq);
    String value(String name) {
      if (eq >= 0) return argument.substring(eq + 1);
      if (i + 1 >= args.length) _fail('$name needs a value');
      return args[++i];
    }

    switch (option) {
      case '--scenario':
        scenario = value('--scenario');
      case '--rows':
        final text = value('--rows');
        final parsed = int.tryParse(text);
        if (parsed == null || parsed < 0 || text.startsWith('+')) {
          _fail('--rows takes a whole number, got `$text`');
        }
        count = parsed;
      default:
        _fail('unknown argument `$argument`');
    }
  }
  return switch (scenario) {
    'app' => Scenario(false, count),
    'list' => Scenario(true, count),
    _ => _fail('unknown scenario `$scenario`'),
  };
}

void main(List<String> args) {
  final scenario = parseArgs(args);
  stderr.writeln('flutter-bench: $scenario');
  runApp(BenchApp(scenario));
}

class BenchApp extends StatelessWidget {
  const BenchApp(this.scenario, {super.key});
  final Scenario scenario;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: scenario.list ? 'gui-bench list' : 'gui-bench app',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(
        colorScheme: ColorScheme.fromSeed(
          seedColor: rgb(primary),
          primary: rgb(primary),
        ),
        scaffoldBackgroundColor: rgb(pageBg),
      ),
      home: Scaffold(
        body: scenario.list
            ? OrderList(scenario.count)
            : Dashboard(scenario.count),
      ),
    );
  }
}
