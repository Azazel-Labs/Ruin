import XCTest

/// Uses the app with the buttons of an Apple TV's remote, as `check.py` does with a Google TV's: along the rows, into a
/// show, on in it, stopped, back, out of the app and in again. What's on the screen says what each did. XCTest can't
/// put a finger on the remote's touch surface, so that has only the tests in `src/tv/tests.rs`.
final class Remote: XCTestCase {
    let app = XCUIApplication(bundleIdentifier: "labs.azazel.ruin.lamplight")

    /// What the TV shows, in the page's pixels: 960 by 540.
    struct Shown {
        static let wide = 960, high = 540
        var bytes = [UInt8](repeating: 0, count: wide * high * 4)

        init(_ image: CGImage) {
            let space = CGColorSpace(name: CGColorSpace.sRGB)!
            bytes.withUnsafeMutableBytes { to in
                let context = CGContext(
                    data: to.baseAddress, width: Shown.wide, height: Shown.high, bitsPerComponent: 8,
                    bytesPerRow: Shown.wide * 4, space: space, bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)!
                context.interpolationQuality = .none
                context.draw(image, in: CGRect(x: 0, y: 0, width: Shown.wide, height: Shown.high))
            }
        }

        func near(_ x: Int, _ y: Int, _ color: [Int]) -> Bool {
            let at = (y * Shown.wide + x) * 4
            return (0..<3).allSatisfy { abs(Int(bytes[at + $0]) - color[$0]) <= 8 }
        }

        /// The page's own ground, beside its large picture.
        var isOpen: Bool { near(8, 200, [0x0C, 0x0B, 0x10]) }

        /// Whether the show whose left edge is at `x` has the white line around it that the one with the focus has.
        func focus(_ x: Int) -> Bool {
            let edge = x + 96 - 106
            let white = [370, 384, 398].flatMap { y in (-3...2).filter { near(edge + $0, y, [255, 255, 255]) } }
            return white.count >= 3
        }

        /// How many pixels of the player's bar are filled: none when its controls aren't there.
        var bar: Int {
            (480..<516).map { y in (0..<Shown.wide).filter { near($0, y, [0xFF, 0xCF, 0x7A]) }.count }.max()!
        }
    }

    func screen() -> Shown { Shown(XCUIScreen.main.screenshot().image.cgImage!) }

    func press(_ button: XCUIRemote.Button, times: Int = 1) {
        for _ in 0..<times {
            XCUIRemote.shared.press(button)
            usleep(700_000)
        }
    }

    func wait(_ what: String, _ seconds: Double = 30, _ ready: (Shown) -> Bool) {
        let end = Date() + seconds
        var done = ready(screen())
        while !done && Date() < end {
            usleep(300_000)
            done = ready(screen())
        }
        let picture = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        picture.name = what
        picture.lifetime = .keepAlways
        add(picture)
        XCTAssert(done, "\(what): not after \(seconds) s")
    }

    func testRemote() {
        continueAfterFailure = false
        app.launch()
        wait("it opens at the first show", 90) { $0.isOpen && $0.focus(48) }
        press(.right)
        wait("Right goes to the second show") { $0.focus(48 + 210) && !$0.focus(48) }
        press(.down)
        wait("Down goes to the next row's first") { $0.focus(48) }
        press(.up)
        wait("Up goes back to where that row was left") { $0.focus(48 + 210) }
        press(.left)
        wait("Left goes to the first") { $0.focus(48) }
        XCUIRemote.shared.press(.right, forDuration: 1.5)
        press(.left)
        wait("Right held goes on along the row") { !$0.focus(48) }
        press(.menu)
        wait("Back goes to the start of the row") { $0.focus(48) }

        press(.select)
        wait("the middle button plays it") { $0.bar > 0 }
        let began = screen().bar
        wait("the controls go away by themselves") { $0.bar == 0 }
        press(.right, times: 5)
        wait("Right goes on in it") { $0.bar > began + 5 }
        press(.playPause)
        sleep(1)
        let still = screen().bytes
        sleep(2)
        wait("play/pause stops it", 5) { $0.bar > 0 && $0.bytes == still }
        press(.menu)
        wait("Back goes back to the shows") { $0.focus(48) }
        press(.menu)
        XCTAssert(
            app.wait(for: .runningBackground, timeout: 10) || app.state != .runningForeground, "and then out of the app")

        app.terminate()
        app.launch()
        wait("opened again, it's at the first show", 90) { $0.isOpen && $0.focus(48) }
        press(.select)
        wait("and goes on where it was") { $0.bar > began + 5 }
    }
}
