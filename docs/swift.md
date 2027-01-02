# Ruin from Swift

An element of a page is a value with everything on it, and every function of the C API is there as well:

```swift
let doc = html.withCString { ruin_document_from_html(RuinStr(ptr: $0, len: html.utf8.count)) }!

guard let shop = RuinElement(doc, id: "shop") else { return }
for row in shop.children { print(row.text) }
let potion = shop.addElement("li", ["class": "row"])
potion?.text = "Potion"
if potion?.setClass("new", on: true) == true { playSound() }   // it wasn't new before
let pressed = RuinElement(doc, node: event.node)               // of an event's number
```

It's for Swift 5.10 and later, on Apple's systems, Linux and Windows, and doesn't need Foundation. How a page is made, updated
and drawn is in [Embedding from C](guide.md#embedding-from-c). [The Apple Watch sample](../examples/apple-watch/README.md) is a whole app.

- [Setup](#setup)
- [Elements](#elements)

## Setup

**In an app's own target:** add [`RuinElement.swift`](../crates/ruin-capi/bindings/swift/Sources/Ruin/RuinElement.swift) to it, include
[`ruin.h`](../crates/ruin-capi/include/ruin.h) in its bridging header, and link the library.

**As a package:** put a `ruin.toml` with a `[swift]` table beside your app's `Package.swift`, and in a checkout of Ruin run
`cargo xtask wrappers ../my-app/ruin.toml`. [It writes](wrappers.md) the library, the header and the package:

```swift
dependencies: [.package(path: "ruin/swift")],
targets: [.executableTarget(name: "MyApp", dependencies: [.product(name: "Ruin", package: "swift")])]
```

`import Ruin` then has both the C API and `RuinElement`. Tell the build where the library is:

```sh
swift build -Xlinker -Lruin/lib
```

The system has to find the library when the app runs, too: put it beside the program on Windows, and in a folder of
`LD_LIBRARY_PATH` or the program's rpath elsewhere.

## Elements

- **What isn't there is `nil`:** `parent`, `nextSibling`, `attribute("title")`.
- **A property that can be set is set:** `name.value = "Ada"`, `sound.checked = true`. A method that sets something returns whether it
  changed anything: `setClass`, `setAttribute`, `setStyle`.
- **What fails says why,** to `RuinElement.onFailure`, and gives an empty value: ``no element has the id `sohp` ``. It prints until you
  set it to your own log, once, before the first page: `RuinElement.onFailure = { logger.error("\($0)") }`. While you develop,
  `{ fatalError($0) }` stops there. Nothing is thrown, as a property that's set can't throw.
- **For an element that may not be there,** `RuinElement.find(doc, id: "tip")` says nothing. `exists` is `false` for one that was removed.
- **It's a page and a number,** so it's free to copy, compare and keep in a `Set`. `node` is the number, for a function of the C
  API. It doesn't keep the page: don't use one after `ruin_document_free`, nor in a page that was loaded again.
- **`children`** has the elements, and `childNodes` the text between them too. Both are lists of what's there now, so change the page
  as you go through them.
- **To keep one, keep its name:** `static let play = RuinElementRef(id: "play")`, then `play.in(doc)?.text = "Resume"`. It finds the
  element again after the page was loaded again, where a `RuinElement` is gone. `RuinElementRef(list: "shop", key: "potion")` is the
  row of the list `#shop` whose [`data-key`](binding.md#lists-and-records) is `potion`. `find` says nothing when there's none.
- **What can be left out is named:** `list.addElement("li", before: first)`, `tip.showPopover(invoker: button)`, `ask.closeDialog(value: "yes")`.
  `user` is who acts, for a page that several people use at once.

Each member's comment is its C function's, and names it.
