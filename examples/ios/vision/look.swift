// Uses the sample in the Vision Pro simulator for the README's animation, with the Mac's pointer over the Simulator's
// window: visionOS's simulator takes where it is for where the user looks, and a click for a pinch. It prints when each
// pinch was, as seconds since 1970, and where, as parts of the headset's picture.
import CoreGraphics
import Foundation

let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
let found = windows.filter { $0["kCGWindowOwnerName"] as? String == "Simulator" }
    .map { CGRect(dictionaryRepresentation: $0["kCGWindowBounds"] as! CFDictionary)! }
    .max { $0.width * $0.height < $1.width * $1.height }
guard let window = found else {
    print("no Simulator window")
    exit(1)
}
// The headset's picture is 16 to 9, under the window's title bar.
let bar = window.height - window.width * 9 / 16

/// Where the user looks, in points of a picture 1920 wide.
var eye = CGPoint(x: 1150, y: 402)

func say(_ what: String) {
    print("FILM", String(format: "%.3f", Date().timeIntervalSince1970), what, Int(eye.x), Int(eye.y))
    fflush(stdout)
}

var last = CGPoint.zero

func post(_ type: CGEventType) {
    let place = CGPoint(x: window.minX + window.width * eye.x / 1920,
                        y: window.minY + bar + (window.height - bar) * eye.y / 1080)
    let event = CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: place, mouseButton: .left)
    // The Simulator moves a held pinch by how far the mouse went, not to where it is.
    event?.setDoubleValueField(.mouseEventDeltaX, value: place.x - last.x)
    event?.setDoubleValueField(.mouseEventDeltaY, value: place.y - last.y)
    event?.post(tap: .cghidEventTap)
    last = place
}

func wait(_ seconds: Double) { usleep(UInt32(seconds * 1_000_000)) }

/// Moves the eye or a held pinch: slow, fast, slow.
func go(_ x: Double, _ y: Double, _ seconds: Double, as type: CGEventType = .mouseMoved) {
    let from = eye, start = Date()
    var part = 0.0
    while part < 1 {
        part = min(1, Date().timeIntervalSince(start) / seconds)
        let eased = part * part * (3 - 2 * part)
        eye = CGPoint(x: from.x + (x - from.x) * eased, y: from.y + (y - from.y) * eased)
        post(type)
        wait(1.0 / 60)
    }
}

func pinch(_ what: String) {
    say("\(what) down")
    post(.leftMouseDown)
    wait(0.12)
    post(.leftMouseUp)
    say("\(what) up")
}

func look(_ x: Double, _ y: Double) {
    go(x, y, 0.6)
    wait(0.7)
}

if CommandLine.arguments.last == "wake" {
    // The simulator takes its first pinches for something else. This is a part of the page with nothing in it.
    for _ in 1...3 {
        look(980, 780)
        pinch("nothing")
        wait(3)
    }
    look(1150, 402)
    exit(0)
}
/// How long a busy Mac may take to show what a pinch did. cut.py takes out what's left of the wait.
let answer = 7.0

say("start")
wait(1)
look(800, 519)
pinch("skip")
wait(answer)
look(790, 480)
pinch("wifi")
wait(answer)
look(1066, 590)
say("volume down")
post(.leftMouseDown)
wait(1)
go(780, 590, 1.2, as: .leftMouseDragged)
wait(0.1)
go(1250, 590, 1.6, as: .leftMouseDragged)
wait(0.1)
go(1066, 590, 1, as: .leftMouseDragged)
wait(0.3)
post(.leftMouseUp)
say("volume up")
wait(answer)
look(960, 724)
wait(1)
look(862, 840)
wait(1)
look(800, 519)
pinch("skip")
wait(answer)
look(790, 480)
pinch("wifi")
wait(answer)
go(1150, 402, 0.6)
wait(4)
say("end")
