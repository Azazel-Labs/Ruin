//
// An element of a page, as a value with everything on it. Swift 5.10 or later, over ruin.h, with no Foundation: it goes into an app's own target
// beside a bridging header that has ruin.h, or comes with the package it's in.
//
//     guard let shop = RuinElement(doc, id: "shop") else { return }
//     for row in shop.children { print(row.text) }
//     let row = shop.addElement("li", ["class": "row"])
//     row?.text = "Potion"
//     if row?.setClass("new", on: true) == true { print("it wasn't new before") }
//     let pressed = RuinElement(doc, node: event.node)
//
// What isn't there is nil. A call that fails says why to `RuinElement.onFailure`, which prints it until the app sets one of its
// own, and gives an empty value: nothing is thrown, as a property that's set can't throw. The comments are the C functions' own.

#if canImport(CRuin)
@_exported import CRuin
#endif

/// An element of a page, or a piece of text in one. It's a page and a number, so it's free to copy and compare, and doesn't keep the
/// element on the page, nor the page itself: don't use one after `ruin_document_free`.
public struct RuinElement: Hashable, CustomStringConvertible {
    /// The page it's in.
    public let document: OpaquePointer
    /// Its number, for a function of the C API.
    public let node: RuinNode

    /// What's told why a call here failed, on the thread that made it: ``no element has the id `shop` ``. Set it once, before the first
    /// page, to the app's own log, or to something that stops while it's being developed: `{ fatalError($0) }`.
    nonisolated(unsafe) public static var onFailure: (_ why: String) -> Void = { print("ruin: \($0)") }

    /// The element with a number that the C API gave, such as an event's. It's nil for `RUIN_NO_NODE`.
    public init?(_ document: OpaquePointer, node: RuinNode) {
        if node == RUIN_NO_NODE { return nil }
        self.document = document
        self.node = node
    }

    /// The element whose `id` is `id`: `RuinElement(doc, id: "play")?.text = "Go"`. It fails when there's none, so a misspelled `id` is
    /// said by its name. `find` is for one that may not be there.
    public init?(_ document: OpaquePointer, id: String) {
        guard let found = Self.find(document, id: id) else {
            Self.onFailure("no element has the id `\(id)`")
            return nil
        }
        self = found
    }

    /// The element whose `id` is `id`, or nil, which isn't a failure.
    public static func find(_ document: OpaquePointer, id: String) -> RuinElement? {
        with(id) { id in RuinElement(document, node: ruin_document_element(document, id)) }
    }

    /// The page's `<body>`.
    public static func body(_ document: OpaquePointer) -> RuinElement? {
        RuinElement(document, node: ruin_document_body(document))
    }

    /// Whether it's in its page still. This never fails.
    public var exists: Bool { ruin_document_contains(document, node) }

    /// Its `id`, if it has one. `closestID` is its own or the nearest one's around it.
    public var id: String? { attribute("id") }

    /// The elements directly in it, in order, without the text between them: those there are now, so the page can be changed while
    /// they're gone through.
    public var children: [RuinElement] { childNodes.filter { !$0.tag.isEmpty } }

    /// `children`, and the pieces of text among them, whose `tag` is empty.
    public var childNodes: [RuinElement] { Array(sequence(state: firstChild) { at in
        defer { at = at?.nextSibling }
        return at
    }) }

    /// Its tag and its `id`, for a log: `button#play`. This never fails.
    public var description: String {
        guard exists else { return "an element that was removed" }
        let tag = self.tag
        return tag.isEmpty ? "\"\(text)\"" : id.map { "\(tag)#\($0)" } ?? tag
    }

    /// Makes an element `tag` with `attributes`, puts it into this one before its child `before` (after its last when that's left
    /// out), and returns it: `list.addElement("li", ["class": "row"])`. Nothing is parsed.
    ///
    /// In C: `ruin_document_create_element`.
    @discardableResult
    public func addElement(
        _ tag: String, _ attributes: KeyValuePairs<String, String> = [:], before: RuinElement? = nil
    ) -> RuinElement? {
        guard ready("addElement", before, "before") else { return nil }
        let r = Self.with(tag) { tag in
            Self.with(attributes) { attributes in
                ruin_document_create_element(
                    document, node, before?.node ?? RUIN_NO_NODE, tag, attributes.baseAddress, attributes.count)
            }
        }
        answered()
        return RuinElement(document, node: r)
    }

    /// Parses `html`, puts what it makes into this element before its child `before` (after its last when that's left out), and
    /// returns that: the elements and pieces of text that aren't in another of them. What's wrong with the markup is in
    /// `ruin_document_diagnostics`.
    ///
    /// In C: `ruin_document_insert_html`.
    @discardableResult
    public func addHTML(_ html: String, before: RuinElement? = nil) -> [RuinElement] {
        guard ready("addHTML", before, "before") else { return [] }
        var first = RuinNode()
        var count = 0
        let status = Self.with(html) { html in
            ruin_document_insert_html(document, node, before?.node ?? RUIN_NO_NODE, html, &first, 1, &count)
        }
        guard worked(status) else { return [] }
        // They're one after another, so the first leads to the rest.
        var at = RuinElement(document, node: first)
        return (0..<count).compactMap { _ in
            defer { at = at?.nextSibling }
            return at
        }
    }
@members

    /// Whether `other` can be given to a call of `member`, as it's in the same page. A call's own failure can then be told from an answer that
    /// looks like one.
    private func ready(_ member: String, _ other: RuinElement? = nil, _ name: String = "") -> Bool {
        if let other, other.document != document {
            Self.onFailure("`\(member)` was given an element of another page as `\(name)`")
            return false
        }
        ruin_clear_last_error()
        return true
    }

    @discardableResult
    private func answered() -> Bool {
        if ruin_last_status() == RUIN_OK { return true }
        Self.onFailure(Self.copy(ruin_last_error()) ?? "")
        return false
    }

    @discardableResult
    private func worked(_ status: RuinStatus) -> Bool { status == RUIN_OK || answered() }

    private func changed(_ change: RuinChange) -> Bool {
        if change == RUIN_CHANGE_FAILED { answered() }
        return change == RUIN_CHANGED
    }

    /// Ruin's text as the app's own, or nil for none.
    private static func copy(_ text: RuinStr) -> String? {
        text.ptr.map { String(decoding: UnsafeRawBufferPointer(start: $0, count: text.len), as: UTF8.self) }
    }

    /// Text as Ruin takes it, for as long as `use` runs.
    fileprivate static func with<T>(_ text: String?, _ use: (RuinStr) -> T) -> T {
        guard var text else { return use(RuinStr()) }
        return text.withUTF8 { bytes in
            bytes.withMemoryRebound(to: CChar.self) { use(RuinStr(ptr: $0.baseAddress, len: $0.count)) }
        }
    }

    /// Attributes as Ruin takes them, for as long as `use` runs.
    private static func with<T>(
        _ attributes: KeyValuePairs<String, String>, _ use: (UnsafeBufferPointer<RuinAttr>) -> T
    ) -> T {
        var bytes: [UInt8] = []
        let ends = attributes.map { name, value in
            bytes += name.utf8
            let end = bytes.count
            bytes += value.utf8
            return (name: end, value: bytes.count)
        }
        return bytes.withUnsafeBufferPointer { bytes in
            bytes.withMemoryRebound(to: CChar.self) { bytes in
                func text(_ start: Int, _ end: Int) -> RuinStr {
                    RuinStr(ptr: bytes.baseAddress.map { $0 + start }, len: end - start)
                }
                var start = 0
                let all = ends.map { end in
                    defer { start = end.value }
                    return RuinAttr(name: text(start, end.name), value: text(end.name, end.value))
                }
                return all.withUnsafeBufferPointer(use)
            }
        }
    }

    /// A struct as Ruin reads it, for as long as `use` runs.
    private static func with<V, T>(_ value: V?, _ use: (UnsafePointer<V>?) -> T) -> T {
        guard let value else { return use(nil) }
        return withUnsafePointer(to: value) { use($0) }
    }
}

/// An element by its name, to keep in a property: it's found again when the page was loaded again, or the element was taken away and
/// made anew.
///
///     static let play = RuinElementRef(id: "play")
///     static let potion = RuinElementRef(list: "shop", key: "potion") // the row with that key in the list #shop
///
///     play.in(doc)?.text = "Resume"
///     if let row = potion.find(doc) { row.setClass("new", on: true) }
///
/// It remembers which element it found, so finding that again costs little. Use one on one thread at a time, as a page is. For
/// something that may be any element, keep the `RuinElement`: it's that one alone, and nothing once it's gone.
public final class RuinElementRef: Hashable, CustomStringConvertible, @unchecked Sendable {
    /// Its `id`, or its list's.
    public let id: String
    /// The key of a row, or nil.
    public let key: String?
    /// The number of the element it was last.
    private var last = RUIN_NO_NODE

    /// The element whose `id` is `id`.
    public init(id: String) {
        self.id = id
        key = nil
    }

    /// The row with `key` in the list whose `id` is `list`: `<ul id="shop">` with
    /// `<li data-for="item in shop" data-key="item.name">` in it.
    public init(list: String, key: String) {
        id = list
        self.key = key
    }

    /// The row with a key that's a whole number.
    public convenience init(list: String, key: Int) {
        self.init(list: list, key: String(key))
    }

    /// The element in `document`, or nil, which isn't a failure.
    public func find(_ document: OpaquePointer) -> RuinElement? {
        last = RuinElement.with(id) { id in
            RuinElement.with(key) { key in ruin_document_find(document, id, key, last) }
        }
        return RuinElement(document, node: last)
    }

    /// The element in `document`. It fails when there's none, and says its name.
    public func `in`(_ document: OpaquePointer) -> RuinElement? {
        let found = find(document)
        if found == nil { RuinElement.onFailure(key == nil ? "no element has the id `\(id)`" : "there's no \(self)") }
        return found
    }

    /// What it names, for a log: `#play`, or ``row `potion` in the list `shop` ``.
    public var description: String { key.map { "row `\($0)` in the list `\(id)`" } ?? "#\(id)" }

    /// Whether both name the same.
    public static func == (a: RuinElementRef, b: RuinElementRef) -> Bool { a.id == b.id && a.key == b.key }

    public func hash(into hasher: inout Hasher) {
        hasher.combine(id)
        hasher.combine(key)
    }
}
