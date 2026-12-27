import XCTest

/// Runs the app in Apple's watch simulator, and checks what a watch does to it. The pictures are kept with the results.
@MainActor
final class WatchTests: XCTestCase {
    func testTheCrownAFingerAndATap() throws {
        let app = XCUIApplication()
        app.launch()
        XCTAssert(app.images["World clock"].waitForExistence(timeout: 30))
        sleep(2)
        let face = picture("1-face")

        XCUIDevice.shared.rotateDigitalCrown(delta: 0.5)
        sleep(2)
        let turned = picture("2-crown")
        XCTAssertNotEqual(face, turned, "the crown scrolls")

        app.swipeUp()
        sleep(3)
        let dragged = picture("3-swiped")
        XCTAssertNotEqual(turned, dragged, "a finger scrolls")

        app.coordinate(withNormalizedOffset: CGVector(dx: 0.4, dy: 0.5)).tap()
        sleep(1)
        XCTAssertNotEqual(dragged, picture("4-tapped"), "a tap picks a city")

        XCUIDevice.shared.rotateDigitalCrown(delta: -20)
        sleep(2)
        picture("5-face-with-the-city")
    }

    @discardableResult
    private func picture(_ name: String) -> Data {
        let screen = XCUIScreen.main.screenshot()
        let kept = XCTAttachment(screenshot: screen)
        kept.name = name
        kept.lifetime = .keepAlways
        add(kept)
        return screen.pngRepresentation
    }
}
