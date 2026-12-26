import SwiftUI

/// The world clock of the Wear OS sample, on Apple Watch: the same page, `examples/wear/page.html`.
@main
struct WorldClock: App {
    var body: some Scene {
        WindowGroup { ClockView() }
    }
}

struct ClockView: View {
    @StateObject private var page = RuinPage(html: ClockView.html)
    @State private var clock = Clock()
    @State private var crown = 0.0
    @Environment(\.displayScale) private var scale
    /// The watch dimmed its screen, as nobody is looking.
    @Environment(\.isLuminanceReduced) private var dimmed

    var body: some View {
        GeometryReader { screen in
            TimelineView(Ticks(moving: page.moving)) { _ in
                if let picture = page.picture(screen.size, scale: scale, dimmed: dimmed, change: clock.change) {
                    Image(picture, scale: scale, label: Text("World clock"))
                }
            }
        }
        .contentShape(Rectangle())
        .gesture(DragGesture(minimumDistance: 0)
            .onChanged { page.touch($0.location) }
            .onEnded { page.touch($0.location, lifted: true) })
        // After the gesture, so a finger is measured from the screen's corner, as the page is.
        .ignoresSafeArea()
        .focusable()
        .digitalCrownRotation($crown, from: -1_000_000, through: 1_000_000, sensitivity: .high)
        .onChange(of: crown) { old, new in page.scroll("list", by: new - old) }
    }

    private static let html: String = {
        guard let file = Bundle.main.url(forResource: "page", withExtension: "html"),
            let html = try? String(contentsOf: file, encoding: .utf8)
        else { fatalError("the app has no page.html") }
        return html
    }()
}

/// When the page may need drawing: as each minute starts, and thirty times a second while it moves by itself. The
/// watch asks for a frame a minute at most while it's dimmed.
struct Ticks: TimelineSchedule {
    var moving: Bool

    func entries(from start: Date, mode: TimelineScheduleMode) -> AnyIterator<Date> {
        var next = start
        let often = moving && mode == .normal
        return AnyIterator {
            defer {
                let minute = (next.timeIntervalSinceReferenceDate / 60).rounded(.down) + 1
                next = often ? next + 1 / 30 : Date(timeIntervalSinceReferenceDate: minute * 60)
            }
            return next
        }
    }
}
