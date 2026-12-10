// The canvas parity probe: loads page.html?case=<name> for each case in a hidden WKWebView, waits for the page's
// "done" title and writes window.__out (JSON) to <out dir>/<name>.json. Run by scripts/parity/canvas3d.sh.
// swiftc probe.swift -o <bin>; <bin> <page.html> <out dir> <case>...
import AppKit
import WebKit

let args = Array(CommandLine.arguments.dropFirst())
let page = URL(fileURLWithPath: args[0])
let outDir = URL(fileURLWithPath: args[1])
let cases = Array(args.dropFirst(2))
// Read access to the repo, for the bundle and the page.
let root = page.deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()

let app = NSApplication.shared
app.setActivationPolicy(.prohibited)
let window = NSWindow(contentRect: NSRect(x: -3000, y: -3000, width: 420, height: 440), styleMask: [.borderless], backing: .buffered, defer: false)
let web = WKWebView(frame: NSRect(x: 0, y: 0, width: 420, height: 440))
window.contentView = web
window.orderFrontRegardless()
var failed = false

func run(_ k: Int) {
    if k == cases.count { exit(failed ? 1 : 0) }
    let name = cases[k]
    var comps = URLComponents(url: page, resolvingAgainstBaseURL: false)!
    comps.queryItems = [URLQueryItem(name: "case", value: name)]
    web.loadFileURL(comps.url!, allowingReadAccessTo: root)
    func poll(_ tries: Int) {
        web.evaluateJavaScript("document.title") { title, _ in
            guard (title as? String) == "done \(name)" else {
                if tries > 400 { print("\(name): timed out (\(title ?? "nil"))"); failed = true; run(k + 1); return }
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.05) { poll(tries + 1) }
                return
            }
            web.evaluateJavaScript("JSON.stringify(window.__out)") { json, err in
                guard let json = json as? String else { print("\(name): \(err!)"); failed = true; run(k + 1); return }
                try! json.write(to: outDir.appendingPathComponent("\(name).json"), atomically: true, encoding: .utf8)
                print("\(name): \(json.count / 1024) KiB")
                run(k + 1)
            }
        }
    }
    poll(0)
}
DispatchQueue.main.async { run(0) }
app.run()
