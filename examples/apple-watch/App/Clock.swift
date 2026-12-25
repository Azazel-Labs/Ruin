import Foundation

/// What the watch shows: the time here and in ten cities. It changes the page once a minute, and when a button is
/// pressed, so nothing is drawn in between.
@MainActor
final class Clock {
    /// The cities, by their button's `id`, and what the time zone database calls their time.
    private static let cities = [
        ("honolulu", "Honolulu", "Pacific/Honolulu"), ("los-angeles", "Los Angeles", "America/Los_Angeles"),
        ("new-york", "New York", "America/New_York"), ("sao-paulo", "São Paulo", "America/Sao_Paulo"),
        ("london", "London", "Europe/London"), ("paris", "Paris", "Europe/Paris"),
        ("nairobi", "Nairobi", "Africa/Nairobi"), ("mumbai", "Mumbai", "Asia/Kolkata"),
        ("tokyo", "Tokyo", "Asia/Tokyo"), ("sydney", "Sydney", "Australia/Sydney"),
    ]
    private static let skies = ["night", "dawn", "day", "dusk"]

    // What the user chose, kept between runs.
    private var hours24 = UserDefaults.standard.bool(forKey: "hours24")
    private var pinned = UserDefaults.standard.string(forKey: "pinned")
    /// The minute the page last showed.
    private var shown: Int?

    /// Takes in what was pressed, and shows the time.
    func change(_ page: RuinPage, pressed: [RuinNode]) {
        for button in pressed {
            let id = page.id(button)
            if id == "face" {
                hours24.toggle()
            } else {
                pinned = pinned == id ? nil : id
            }
            UserDefaults.standard.set(hours24, forKey: "hours24")
            UserDefaults.standard.set(pinned, forKey: "pinned")
            shown = nil
        }
        let now = Date()
        let minute = Int(now.timeIntervalSince1970 / 60)
        if minute != shown {
            shown = minute
            show(now, on: page)
        }
    }

    private func show(_ now: Date, on page: RuinPage) {
        let here = Local(now, in: .current)
        page.set(page.element("day"), text: here.format("EEE d MMM"))
        page.set(page.element("time"), text: time(here))
        var face = ""
        for (id, name, zone) in Self.cities {
            guard let zone = TimeZone(identifier: zone), let button = page.element(id) else { continue }
            let there = Local(now, in: zone)
            let parts = page.children(button)
            page.set(parts[1], text: "\(there.day(from: here)), \(there.apart(from: here))")
            page.set(parts[2], text: time(there))
            for sky in Self.skies {
                page.set(button, class: sky, sky == there.sky)
            }
            page.set(button, class: "on", id == pinned)
            if id == pinned {
                face = "\(name) \(time(there))"
            }
        }
        page.set(page.element("pinned"), text: face)
    }

    private func time(_ local: Local) -> String {
        local.format(hours24 ? "HH:mm" : "h:mm")
    }
}

/// A moment by the clocks of one time zone.
private struct Local {
    let moment: Date
    let zone: TimeZone
    private let calendar: Calendar

    init(_ moment: Date, in zone: TimeZone) {
        self.moment = moment
        self.zone = zone
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = zone
        self.calendar = calendar
    }

    func format(_ pattern: String) -> String {
        let format = DateFormatter()
        format.locale = Locale(identifier: "en_US_POSIX")
        format.timeZone = zone
        format.dateFormat = pattern
        return format.string(from: moment)
    }

    var sky: String {
        switch calendar.component(.hour, from: moment) {
        case 5...7: "dawn"
        case 8...16: "day"
        case 17...19: "dusk"
        default: "night"
        }
    }

    func day(from here: Local) -> String {
        // Days that start by one clock, to compare the dates alone.
        let there = here.calendar.date(from: calendar.dateComponents([.year, .month, .day], from: moment))!
        switch here.calendar.dateComponents([.day], from: here.calendar.startOfDay(for: here.moment), to: there).day {
        case 1: return "Tomorrow"
        case -1: return "Yesterday"
        default: return "Today"
        }
    }

    /// How far ahead the clocks there are: `+5½h`.
    func apart(from here: Local) -> String {
        let minutes = (zone.secondsFromGMT(for: moment) - here.zone.secondsFromGMT(for: moment)) / 60
        if minutes == 0 { return "same time" }
        let hours = abs(minutes) / 60
        let part = [15: "¼", 30: "½", 45: "¾"][abs(minutes) % 60] ?? ""
        return "\(minutes < 0 ? "−" : "+")\(hours == 0 ? "" : String(hours))\(part)h"
    }
}
