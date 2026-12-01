// Window inspection without any permission prompt (CGWindowList bounds/layers).
//
//   swift scripts/windows.swift <owner name>   one line per on-screen window of that app:
//                                               layer (0 = normal, >0 = floating) and bounds
//   swift scripts/windows.swift --at X Y       the top-most normal (layer 0) window containing
//                                               global point X,Y, or "desktop" if none
// Bounds are global points, top-left origin.
import CoreGraphics
import Foundation

let args = Array(CommandLine.arguments.dropFirst())
let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []

func bounds(_ w: [String: Any]) -> CGRect {
    let b = w[kCGWindowBounds as String] as? [String: Any] ?? [:]
    func n(_ k: String) -> CGFloat { CGFloat((b[k] as? NSNumber)?.doubleValue ?? 0) }
    return CGRect(x: n("X"), y: n("Y"), width: n("Width"), height: n("Height"))
}
func describe(_ w: [String: Any]) -> String {
    let r = bounds(w)
    return "layer=\(w[kCGWindowLayer as String] ?? "?") x=\(Int(r.minX)) y=\(Int(r.minY)) w=\(Int(r.width)) h=\(Int(r.height))"
}

if args.first == "--at", args.count == 3, let x = Double(args[1]), let y = Double(args[2]) {
    let p = CGPoint(x: x, y: y)
    // The list is front-to-back, so the first hit is the window a click would reach.
    if let w = list.first(where: { ($0[kCGWindowLayer as String] as? Int) == 0 && bounds($0).contains(p) }) {
        print("\(w[kCGWindowOwnerName as String] ?? "?") \(describe(w))")
    } else {
        print("desktop")
    }
} else {
    let owner = args.first ?? ""
    for w in list where (w[kCGWindowOwnerName as String] as? String) == owner {
        print(describe(w))
    }
}
