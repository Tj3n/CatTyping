import Cocoa
import MetalKit
// Usage: metalfloor DRAWS SECONDS -> transparent 420x440 Metal window at the bottom-right, 4x MSAA, 30 fps,
// DRAWS separate draw calls a frame (each moves), the native counterpart of the WKWebView harness.
let args = CommandLine.arguments
let draws = Int(args[1])!
let secs = Double(args[2])!
let src = """
#include <metal_stdlib>
using namespace metal;
struct V { float4 p [[position]]; float4 c; };
vertex V vs(uint vid [[vertex_id]], constant float2 *pts [[buffer(0)]], constant float4 &u [[buffer(1)]]) {
  V o; o.p = float4(pts[vid] * u.z + u.xy, 0, 1); o.c = float4(u.w, 0.5, 0.3, 1); return o; }
fragment float4 fs(V i [[stage_in]]) { return i.c; }
"""
final class R: NSObject, MTKViewDelegate {
  let q: MTLCommandQueue; let ps: MTLRenderPipelineState; var t = 0.0
  init(_ v: MTKView) {
    let dev = v.device!
    q = dev.makeCommandQueue()!
    let lib = try! dev.makeLibrary(source: src, options: nil)
    let d = MTLRenderPipelineDescriptor()
    d.vertexFunction = lib.makeFunction(name: "vs"); d.fragmentFunction = lib.makeFunction(name: "fs")
    d.colorAttachments[0].pixelFormat = v.colorPixelFormat; d.rasterSampleCount = v.sampleCount
    ps = try! dev.makeRenderPipelineState(descriptor: d)
  }
  func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) {}
  func draw(in view: MTKView) {
    guard let rp = view.currentRenderPassDescriptor, let dr = view.currentDrawable else { return }
    let cb = q.makeCommandBuffer()!; let e = cb.makeRenderCommandEncoder(descriptor: rp)!
    e.setRenderPipelineState(ps)
    var tri: [SIMD2<Float>] = [[-1, -1], [1, -1], [0, 1]]
    e.setVertexBytes(&tri, length: MemoryLayout<SIMD2<Float>>.stride * 3, index: 0)
    t += 1.0 / 30
    for i in 0..<draws {
      var u = SIMD4<Float>(Float(sin(t + Double(i))) * 0.8, Float(i % 10) * 0.18 - 0.9, 0.05, Float(i) / Float(max(draws, 1)))
      e.setVertexBytes(&u, length: 16, index: 1)
      e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
    }
    e.endEncoding(); cb.present(dr); cb.commit()
  }
}
let app = NSApplication.shared
app.setActivationPolicy(.accessory)
let frame = NSScreen.main!.visibleFrame
let win = NSWindow(contentRect: NSRect(x: frame.maxX - 440, y: frame.minY + 20, width: 420, height: 440), styleMask: [.borderless], backing: .buffered, defer: false)
win.isOpaque = false; win.backgroundColor = .clear; win.level = .floating; win.ignoresMouseEvents = true
let mv = MTKView(frame: NSRect(x: 0, y: 0, width: 420, height: 440), device: MTLCreateSystemDefaultDevice())
mv.sampleCount = 4; mv.clearColor = MTLClearColor(red: 0, green: 0, blue: 0, alpha: 0)
mv.layer?.isOpaque = false; mv.preferredFramesPerSecond = 30
let r = R(mv); mv.delegate = r
win.contentView = mv; win.orderFrontRegardless()
print("pid \(getpid())"); fflush(stdout)
DispatchQueue.main.asyncAfter(deadline: .now() + secs) { exit(0) }
app.run()
