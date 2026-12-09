// macbench: launches one gui-bench app on macOS and measures what a locked host allows:
// time from exec to the app's first on-screen window (CGWindowList), then, after a settle,
// memory (phys_footprint), CPU time and wakeups over an idle window. JSON on stdout.
import Foundation
import CoreGraphics
import Darwin

func now() -> UInt64 { clock_gettime_nsec_np(CLOCK_UPTIME_RAW) }
func usage(_ pid: pid_t) -> rusage_info_v4? {
    var ri = rusage_info_v4()
    let r = withUnsafeMutablePointer(to: &ri) { p in
        p.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) { proc_pid_rusage(pid, RUSAGE_INFO_V4, $0) }
    }
    return r == 0 ? ri : nil
}
// pids of the process tree rooted at pid (children only, one level deep is enough for run.sh/exec)
func tree(_ root: pid_t) -> [pid_t] {
    var out = [root]
    var buf = [pid_t](repeating: 0, count: 4096)
    var i = 0
    while i < out.count {
        let n = proc_listchildpids(out[i], &buf, Int32(buf.count * MemoryLayout<pid_t>.size))
        if n > 0 { out.append(contentsOf: buf[0..<Int(n)]) }
        i += 1
    }
    return out
}
let args = CommandLine.arguments
guard args.count >= 3 else { print("usage: macbench <idle-seconds> <bin> [args...]"); exit(2) }
let idle = Double(args[1])!
let t0 = now()
let p = Process()
p.executableURL = URL(fileURLWithPath: args[2])
p.arguments = Array(args.dropFirst(3))
p.standardOutput = FileHandle.nullDevice
p.standardError = FileHandle.nullDevice
try! p.run()
let pid = p.processIdentifier
var windowMs: Double? = nil
var winW = 0.0, winH = 0.0
let deadline = t0 + 30_000_000_000
while now() < deadline && p.isRunning {
    let pids = Set(tree(pid))
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    if let w = list.first(where: { pids.contains(($0[kCGWindowOwnerPID as String] as? pid_t) ?? -1)
        && (($0[kCGWindowBounds as String] as? [String: Double])?["Width"] ?? 0) >= 200 }) {
        windowMs = Double(now() - t0) / 1e6
        let b = w[kCGWindowBounds as String] as! [String: Double]
        winW = b["Width"]!; winH = b["Height"]!
        break
    }
    usleep(500)
}
var res: [String: Any] = ["window_ms": windowMs as Any, "window_w": winW, "window_h": winH]
if idle > 0 && windowMs != nil {
    Thread.sleep(forTimeInterval: 2.0) // settle: first content, fonts, caches
    let pids = tree(pid)
    let a = pids.compactMap(usage)
    let ta = now()
    Thread.sleep(forTimeInterval: idle)
    let b = tree(pid).compactMap(usage)
    let tb = now()
    func sum(_ u: [rusage_info_v4], _ f: (rusage_info_v4) -> UInt64) -> Double { Double(u.map(f).reduce(0, +)) }
    // ri_user_time/ri_system_time are in mach absolute units
    var tb_info = mach_timebase_info(); mach_timebase_info(&tb_info)
    let scale = Double(tb_info.numer) / Double(tb_info.denom)
    let cpu = (sum(b) { $0.ri_user_time + $0.ri_system_time } - sum(a) { $0.ri_user_time + $0.ri_system_time }) * scale / 1e6
    let wk = sum(b) { $0.ri_pkg_idle_wkups + $0.ri_interrupt_wkups } - sum(a) { $0.ri_pkg_idle_wkups + $0.ri_interrupt_wkups }
    let secs = Double(tb - ta) / 1e9
    res["processes"] = b.count
    res["footprint_mb"] = sum(b) { $0.ri_phys_footprint } / 1048576
    res["peak_footprint_mb"] = sum(b) { $0.ri_lifetime_max_phys_footprint } / 1048576
    res["idle_cpu_ms_per_s"] = cpu / secs
    res["idle_wakeups_per_s"] = wk / secs
}
if !p.isRunning { res["exited"] = p.terminationStatus }
for q in tree(pid).reversed() { kill(q, SIGTERM) }
usleep(300_000)
for q in tree(pid).reversed() { kill(q, SIGKILL) }
let data = try! JSONSerialization.data(withJSONObject: res, options: [.sortedKeys])
print(String(data: data, encoding: .utf8)!)
