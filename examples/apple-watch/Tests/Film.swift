import XCTest

/// Uses the app for the README's animation, when film.sh asks for it: the crown goes down to Sydney, a tap pins it,
/// the crown goes back up, and a tap on the time picks 24 hours. The simulator's recorder leaves out what changes at once
/// until something moves, so pictures of the start and of what each tap did go in the folder it's given.
@MainActor
final class Film: XCTestCase {
    /// How far the crown turns for the end of the list, which has Sydney in the middle of the screen.
    private let end = 2.5
    private var folder = ""

    func testFilm() throws {
        guard let folder = ProcessInfo.processInfo.environment["FILM"] else { throw XCTSkip("only film.sh needs it") }
        self.folder = folder
        let app = XCUIApplication()
        app.launch()
        XCTAssert(app.images["World clock"].waitForExistence(timeout: 30))
        sleep(5)
        // Once before the film's part, so that nothing is done for the first time in it.
        crown(end)
        crown(-end - 1)
        // Not over the turn of a minute.
        let second = UInt32(Date().timeIntervalSince1970) % 60
        sleep(second < 30 ? 3 : 63 - second)

        picture("start")
        crown(end)
        usleep(500_000)
        tap(app, "pinned")
        usleep(700_000)
        crown(-end - 0.1)
        usleep(500_000)
        tap(app, "hours")
        sleep(3)
    }

    private func crown(_ turns: Double) {
        XCUIDevice.shared.rotateDigitalCrown(delta: turns, velocity: 1)
    }

    private func tap(_ app: XCUIApplication, _ after: String) {
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).press(forDuration: 0.12)
        usleep(300_000)
        picture(after)
    }

    private func picture(_ name: String) {
        try? XCUIScreen.main.screenshot().pngRepresentation.write(to: URL(fileURLWithPath: "\(folder)/\(name).png"))
    }
}
