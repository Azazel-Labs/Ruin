import XCTest

/// Uses the sample for the README's animation: flips two settings, drags the volume, switches the phone to its dark
/// appearance, flips them back and switches the phone back. It prints when each touch was, as seconds since 1970.
final class Film: XCTestCase {
    let app = XCUIApplication(bundleIdentifier: "labs.azazel.ruin.sample")

    func say(_ what: String) { print("FILM", String(format: "%.3f", Date().timeIntervalSince1970), what) }

    /// A place in points on an iPhone 17's screen. The page keeps its distance from the right edge and the status bar.
    func at(_ x: Double, _ y: Double) -> XCUICoordinate {
        let phone = app.frame.size
        let place = CGVector(dx: x + phone.width - 402, dy: phone.height < 874 ? y - 3 : y)
        return app.coordinate(withNormalizedOffset: .zero).withOffset(place)
    }

    func tap(_ x: Double, _ y: Double, _ what: String) {
        say("\(what) \(x) \(y)")
        at(x, y).press(forDuration: 0.12)
        say("\(what) done")
        usleep(500_000)
    }

    func look(_ dark: Bool) {
        say(dark ? "dark" : "light")
        XCUIDevice.shared.appearance = dark ? .dark : .light
        usleep(1_800_000)
    }

    func testFilm() {
        app.activate()
        sleep(5)
        say("screen \(app.frame)")
        // Once before the first touch, where the clip starts, so that iOS has done it before.
        look(true)
        look(false)
        tap(338, 375, "skip")
        tap(338, 320, "wifi")
        say("volume 277 479 to 180")
        at(277, 479).press(forDuration: 0.15, thenDragTo: at(180, 479), withVelocity: 160, thenHoldForDuration: 0.1)
        say("volume 180 479 to 335")
        at(180, 479).press(forDuration: 0.15, thenDragTo: at(335, 479), withVelocity: 200, thenHoldForDuration: 0.1)
        say("volume 335 479 to 277")
        at(335, 479).press(forDuration: 0.15, thenDragTo: at(277, 479), withVelocity: 160, thenHoldForDuration: 0.1)
        say("volume done")
        usleep(500_000)
        look(true)
        tap(338, 320, "wifi")
        tap(338, 375, "skip")
        look(false)
        sleep(1)
    }
}
