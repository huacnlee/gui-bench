import Cocoa
import FlutterMacOS

class MainFlutterWindow: NSWindow {
  override func awakeFromNib() {
    // gui-bench: forward the command line to `main` (the Linux runner does the same), and open a
    // 1280x800 window titled after the scenario. macOS is only for checks; the bench runs on Linux.
    let args = Array(CommandLine.arguments.dropFirst()).filter {
      !$0.hasPrefix("-NS") && !$0.hasPrefix("-Apple") && !$0.hasPrefix("-psn")
    }
    let project = FlutterDartProject()
    project.dartEntrypointArguments = args
    let flutterViewController = FlutterViewController(project: project)
    self.contentViewController = flutterViewController
    self.setContentSize(NSSize(width: 1280, height: 800))
    let list = args.contains("--scenario=list")
      || zip(args, args.dropFirst()).contains { $0 == "--scenario" && $1 == "list" }
    RegisterGeneratedPlugins(registry: flutterViewController)

    super.awakeFromNib()
    self.title = list ? "gui-bench list" : "gui-bench app"
  }
}
