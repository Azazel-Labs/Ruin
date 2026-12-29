import Ruin
import XCTest

/// An element of a page as a value: a list that's gone through, added to and changed, and what's said when something isn't there.
final class ElementTests: XCTestCase {
    private var doc: OpaquePointer!
    nonisolated(unsafe) private static var failures: [String] = []

    override func setUp() {
        RuinElement.onFailure = { Self.failures.append($0) }
        Self.failures = []
        doc = Self.page(
            """
            <body><h1 id='title'>Shop</h1>\
            <ul id='shop'><li id='sword' class='row'>Sword</li> <li class='row'>Shield</li></ul>\
            <input id='name' value='Ada'><input id='sound' type='checkbox'>\
            <div id='tip' popover>Tip</div><dialog id='ask'></dialog></body>
            """)
    }

    override func tearDown() {
        XCTAssertEqual(Self.failures, [], "a call failed that the test doesn't expect to")
        ruin_document_free(doc)
    }

    private static func page(_ html: String) -> OpaquePointer {
        html.withCString { ruin_document_from_html(RuinStr(ptr: $0, len: html.utf8.count)) }
    }

    /// Takes the one failure there was, which says `said`.
    private func failed(_ said: String, line: UInt = #line) {
        XCTAssertEqual(Self.failures.count, 1, "\(Self.failures)", line: line)
        XCTAssertTrue(Self.failures.first?.contains(said) == true, "\(Self.failures)", line: line)
        Self.failures = []
    }

    func testAListIsGoneThroughAndAddedTo() throws {
        let shop = try XCTUnwrap(RuinElement(doc, id: "shop"))
        XCTAssertEqual(shop.children.map(\.text), ["Sword", "Shield"])
        XCTAssertEqual(shop.children.map(\.description), ["li#sword", "li"])
        let potion = try XCTUnwrap(shop.addElement("li", ["class": "row", "title": "Heals → é", "lang": ""]))
        potion.text = "Potion"
        XCTAssertEqual(shop.children.last, potion)
        XCTAssertEqual(shop.children.count, 3)
        XCTAssertEqual(shop.childNodes.count, 4)
        XCTAssertEqual(potion.parent, shop)
        XCTAssertEqual(potion.attribute("title"), "Heals → é")
        XCTAssertEqual(potion.attribute("lang"), "")
        XCTAssertTrue(potion.hasClass("row"))
        XCTAssertNil(potion.id)
        XCTAssertNil(potion.nextSibling)
        XCTAssertEqual(shop.addElement("li", before: potion)?.nextSibling, potion)
    }

    func testMarkupGivesWhatItMade() throws {
        let shop = try XCTUnwrap(RuinElement(doc, id: "shop"))
        let made = shop.addHTML("<li>Bow</li>and<li>Arrow</li>", before: shop.firstChild)
        XCTAssertEqual(made.map(\.text), ["Bow", "and", "Arrow"])
        XCTAssertEqual(made.first, shop.firstChild)
        XCTAssertEqual(made[1].tag, "")
        XCTAssertEqual(shop.addHTML(""), [])
    }

    func testASetterSaysWhetherItChangedAnything() throws {
        let sword = try XCTUnwrap(RuinElement(doc, id: "sword"))
        XCTAssertTrue(sword.setClass("new", on: true))
        XCTAssertFalse(sword.setClass("new", on: true))
        XCTAssertTrue(sword.setAttribute("title", value: "Sharp"))
        XCTAssertTrue(sword.setAttribute("title", value: nil))
        XCTAssertNil(sword.attribute("title"))
        let name = try XCTUnwrap(RuinElement(doc, id: "name"))
        name.value = "Grace"
        XCTAssertEqual(name.value, "Grace")
        let sound = try XCTUnwrap(RuinElement(doc, id: "sound"))
        XCTAssertFalse(sound.checked)
        sound.checked = true
        XCTAssertTrue(sound.checked)
    }

    func testWhatCanBeLeftOutIs() throws {
        let tip = try XCTUnwrap(RuinElement(doc, id: "tip"))
        XCTAssertTrue(tip.showPopover())
        XCTAssertTrue(tip.isPopoverOpen)
        XCTAssertTrue(tip.hidePopover(user: 1))
        XCTAssertTrue(tip.showPopover(invoker: RuinElement(doc, id: "sword")))
        tip.togglePopover()
        let ask = try XCTUnwrap(RuinElement(doc, id: "ask"))
        ask.showModal()
        ask.closeDialog(value: "yes")
        XCTAssertEqual(ask.dialogReturnValue, "yes")
        ask.showDialog()
        ask.closeDialog()
        XCTAssertEqual(ask.dialogReturnValue, "yes")
    }

    func testSeveralResultsHaveTheirNames() throws {
        ruin_document_update(doc, 320, 240, 1)
        let shop = try XCTUnwrap(RuinElement(doc, id: "shop"))
        let rect = shop.rect
        XCTAssertGreaterThan(rect.width, 0)
        XCTAssertEqual(shop.scrollOffset.y, 0)
        let (across, down) = shop.fractionAt(x: rect.x + rect.width / 2, y: rect.y)
        XCTAssertEqual(across, 0.5, accuracy: 0.01)
        XCTAssertEqual(down, 0, accuracy: 0.01)
        shop.setAttribute("style", value: "--gap: 4; --ink: red")
        ruin_document_update(doc, 320, 240, 1)
        XCTAssertEqual(shop.customNumber("--gap"), 4)
        XCTAssertNil(shop.customNumber("--none"))
    }

    func testWhatIsNotThereIsNil() {
        XCTAssertNil(RuinElement.find(doc, id: "nothing"))
        XCTAssertNil(RuinElement(doc, node: RUIN_NO_NODE))
        XCTAssertEqual(RuinElement.body(doc)?.firstChild?.text, "Shop")
        XCTAssertNil(RuinElement(doc, id: "sohp"))
        failed("no element has the id `sohp`")
    }

    func testAReferenceFindsItsElementAgain() throws {
        let sword = RuinElementRef(id: "sword"), bow = RuinElementRef(list: "shop", key: "bow")
        XCTAssertEqual(sword.in(doc), RuinElement(doc, id: "sword"))
        XCTAssertNil(bow.find(doc))
        XCTAssertNil(bow.in(doc))
        failed("there's no row `bow` in the list `shop`")
        RuinElement(doc, id: "shop")?.addHTML("<li data-key='bow'>Bow</li><li data-key='7'>Seven</li>")
        XCTAssertEqual(bow.in(doc)?.text, "Bow")
        XCTAssertEqual(RuinElementRef(list: "shop", key: 7).in(doc)?.text, "Seven")

        // The page again, with something before it.
        let again = Self.page("<body><p id='new'>New</p><p id='sword'>Sabre</p></body>")
        defer { ruin_document_free(again) }
        XCTAssertEqual(sword.in(again)?.text, "Sabre")
        XCTAssertNil(RuinElementRef(id: "sohp").in(again))
        failed("no element has the id `sohp`")
        XCTAssertEqual(sword, RuinElementRef(id: "sword"))
        XCTAssertNotEqual(sword, bow)
        XCTAssertEqual("\(sword)", "#sword")
    }

    func testAnElementThatWasRemovedSaysSo() throws {
        let sword = try XCTUnwrap(RuinElement(doc, id: "sword"))
        sword.remove()
        XCTAssertFalse(sword.exists)
        XCTAssertEqual(sword.description, "an element that was removed")
        XCTAssertFalse(sword.setClass("new", on: true))
        failed("node")
        sword.text = "x"
        failed("node")
        XCTAssertEqual(sword.text, "")
        failed("node")
    }

    func testAnElementOfAnotherPageIsRefused() throws {
        let other = Self.page("<body><p id='far'></p></body>")
        defer { ruin_document_free(other) }
        let far = try XCTUnwrap(RuinElement(other, id: "far"))
        let shop = try XCTUnwrap(RuinElement(doc, id: "shop"))
        far.moveInto(shop)
        failed("`moveInto` was given an element of another page as `parent`")
        XCTAssertNil(shop.addElement("li", before: far))
        failed("`before`")
        XCTAssertNotEqual(far, shop)
    }
}
