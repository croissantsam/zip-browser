import AppKit
import Metal
import QuartzCore
import SwiftUI

/// The page surface.
///
/// The view owns a `CAMetalLayer` and presents one drawable per layout. Page
/// rendering is not implemented yet (milestone M6), so each frame only clears
/// the page area. When `zip-paint` and `zip-gfx` land, the display list is
/// drawn into the same drawable and this class gains no browser logic.
final class BrowserView: NSView {
    private let device: MTLDevice?
    private let commandQueue: MTLCommandQueue?

    override init(frame frameRect: NSRect) {
        let device = MTLCreateSystemDefaultDevice()
        self.device = device
        self.commandQueue = device?.makeCommandQueue()
        super.init(frame: frameRect)
    }

    required init?(coder: NSCoder) {
        let device = MTLCreateSystemDefaultDevice()
        self.device = device
        self.commandQueue = device?.makeCommandQueue()
        super.init(coder: coder)
    }

    override var wantsLayer: Bool {
        get { true }
        set {}
    }

    override var acceptsFirstResponder: Bool {
        true
    }

    override func makeBackingLayer() -> CALayer {
        let layer = CAMetalLayer()
        layer.device = device
        layer.pixelFormat = .bgra8Unorm
        layer.framebufferOnly = true
        layer.isOpaque = true
        layer.contentsScale = window?.backingScaleFactor ?? 1
        return layer
    }

    override func layout() {
        super.layout()
        guard let layer = layer as? CAMetalLayer else {
            return
        }
        let scale = window?.backingScaleFactor ?? 1
        layer.contentsScale = scale
        layer.drawableSize = CGSize(
            width: max(bounds.width * scale, 1),
            height: max(bounds.height * scale, 1)
        )
        render()
    }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        render()
    }

    /// Presents one frame.
    ///
    /// Without a render pipeline, a render pass with no draw calls just clears
    /// the drawable. That proves the Metal path the engine will use.
    func render() {
        guard let layer = layer as? CAMetalLayer,
              let queue = commandQueue,
              let drawable = layer.nextDrawable(),
              let buffer = queue.makeCommandBuffer() else {
            return
        }

        let pass = MTLRenderPassDescriptor()
        pass.colorAttachments[0].texture = drawable.texture
        pass.colorAttachments[0].loadAction = .clear
        pass.colorAttachments[0].storeAction = .store
        pass.colorAttachments[0].clearColor = MTLClearColor(
            red: 1,
            green: 1,
            blue: 1,
            alpha: 1
        )

        buffer.makeRenderCommandEncoder(descriptor: pass)?.endEncoding()
        buffer.present(drawable)
        buffer.commit()
    }
}

/// Hosts the Metal page view in SwiftUI.
struct PageSurface: NSViewRepresentable {
    func makeNSView(context: Context) -> BrowserView {
        BrowserView(frame: .zero)
    }

    func updateNSView(_ nsView: BrowserView, context: Context) {}
}
