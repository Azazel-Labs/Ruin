import SwiftUI

/// A page Ruin draws on a watch. Apple Watch has no Metal for apps, so Ruin's CPU renderer draws the page into an image,
/// which SwiftUI shows. The page is drawn again only when it changed.
@MainActor
final class RuinPage: ObservableObject {
    /// Moves by itself (a fling, an animation), so it's drawn frame after frame.
    @Published private(set) var moving = false
    /// Goes up when the page heard something, which has SwiftUI ask for its picture.
    @Published private var heard = 0

    private let doc: OpaquePointer
    private var picture: CGImage?
    private var scale = 1.0
    private var touching = false

    init(html: String) {
        guard let doc = html.withCString({ ruin_document_from_html(RuinStr(ptr: $0, len: html.utf8.count)) }) else {
            fatalError("Ruin can't read the page")
        }
        self.doc = doc
        ruin_document_set_event_log(doc, true)
    }

    deinit {
        ruin_document_free(doc)
    }

    /// The page at `size` points, as it is now. `change` changes it first, from what was pressed.
    func picture(_ size: CGSize, scale: Double, dimmed: Bool, change: (RuinPage, [RuinElement]) -> Void) -> CGImage? {
        self.scale = scale
        ruin_document_set_time(doc, Self.now)
        ruin_document_set_screen_kind(doc, dimmed ? RUIN_UPDATE_SLOW : RUIN_UPDATE_FAST, RUIN_SCREEN_SHAPE_RECT)
        change(self, pressed)
        let damage = ruin_document_update(doc, UInt32(size.width * scale), UInt32(size.height * scale), Float(scale))
        if damage != RUIN_DAMAGE_NONE || picture == nil {
            picture = draw()
        }
        let moving = ruin_document_is_animating(doc)
        if moving != self.moving {
            // SwiftUI is asking for the view, and takes a change to it after that.
            Task { self.moving = moving }
        }
        return picture
    }

    private func draw() -> CGImage? {
        var image = RuinImage()
        guard ruin_document_render_cpu(doc, &image) == RUIN_OK, let pixels = image.pixels else { return nil }
        defer { ruin_image_free(&image) }
        guard let provider = CGDataProvider(data: Data(bytes: pixels, count: image.len) as CFData) else { return nil }
        return CGImage(
            width: Int(image.width), height: Int(image.height), bitsPerComponent: 8, bitsPerPixel: 32,
            bytesPerRow: Int(image.width) * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!,
            // The page's background is opaque.
            bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.noneSkipLast.rawValue),
            provider: provider, decode: nil, shouldInterpolate: false, intent: .defaultIntent)
    }

    /// A finger at `place`, in points, which is where it was `lifted` or where it is now.
    func touch(_ place: CGPoint, lifted: Bool = false) {
        send(touching ? RUIN_PHASE_MOVE : RUIN_PHASE_DOWN, place)
        // A quick swipe may lift far from where it was last heard of, so it moves there first.
        if lifted { send(RUIN_PHASE_UP, place) }
        touching = !lifted
        heard += 1
    }

    private func send(_ phase: UInt32, _ place: CGPoint) {
        var event = RuinPointerEvent()
        event.phase = phase
        event.kind = RUIN_POINTER_TOUCH
        event.x = Float(place.x * scale)
        event.y = Float(place.y * scale)
        event.pressure = phase == RUIN_PHASE_UP ? 0 : 1
        event.time = Self.now
        ruin_document_pointer_event(doc, &event)
    }

    /// The crown, which scrolls the element with this `id` by so many points.
    func scroll(_ id: String, by points: Double) {
        guard let element = element(id) else { return }
        let at = element.scrollOffset
        element.scrollTo(x: at.x, y: at.y + Float(points * scale))
        heard += 1
    }

    /// The buttons pressed since the last picture.
    private var pressed: [RuinElement] {
        (0..<ruin_document_event_count(doc)).compactMap { index in
            var event = RuinEvent()
            guard ruin_document_event(doc, index, &event, MemoryLayout<RuinEvent>.size), event.kind == RUIN_EVENT_ACTIVATED else { return nil }
            return RuinElement(doc, node: event.node)
        }
    }

    /// The element with this `id`, to change the page with.
    func element(_ id: String) -> RuinElement? {
        RuinElement(doc, id: id)
    }

    private static var now: Double { ProcessInfo.processInfo.systemUptime }
}
