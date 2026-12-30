import XCTest

/// Uses the app for the README's animation, when `check.sh film` asks for it: down to a show in the second row, which plays,
/// goes on, is paused and goes on again, then Back to the shows and to the start of the row.
final class Film: XCTestCase {
    func testFilm() {
        let app = XCUIApplication(bundleIdentifier: "labs.azazel.ruin.lamplight")
        app.launch()
        sleep(10)
        // Each button, and how long to look at what it does.
        let buttons: [(XCUIRemote.Button, Double)] = [
            (.down, 1.3), (.right, 1.1), (.right, 1.3), (.select, 4.5), (.right, 0.3), (.right, 0.3), (.right, 0.8),
            (.playPause, 1.4), (.playPause, 1.2), (.menu, 1.2), (.menu, 1.1), (.up, 2),
        ]
        for (button, look) in buttons {
            XCUIRemote.shared.press(button)
            usleep(UInt32(look * 1_000_000))
        }
        XCTAssertEqual(app.state, .runningForeground)
    }
}
