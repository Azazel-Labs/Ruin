extends Node
## Plays pages/api-selftest.html through RuinView's properties, methods and signals, and as a user through input
## events, then quits with a pass or fail line and exit code. It draws nothing itself, so it runs with --headless.
## CSharpSelftest.cs is the same for C#.


## A game's own view: each of these callbacks used to take the place of Ruin's.
class Hud extends RuinView:
	var calls := {}

	func _ready() -> void: calls["ready"] = true
	func _process(_delta: float) -> void: calls["process"] = true
	func _draw() -> void: calls["draw"] = true
	func _gui_input(_event: InputEvent) -> void: calls["gui_input"] = true
	func _notification(what: int) -> void: calls[what] = true


class Item:
	var name := ""
	var price := 0
	var kind := {"of": "tool"}

	func _init(its_name: String, its_price: int) -> void:
		name = its_name
		price = its_price


## What a page shows when it isn't the view's own script.
class GameState extends RefCounted:
	var gold := 99
	var shop := [{"name": "Lute", "price": 1}]
	var bought := []

	func can_buy(_price: int) -> bool: return true
	func buy(item: Dictionary) -> void: bought.append(item.name)


## A script that is its page: nothing is registered.
class Shop extends RuinView:
	var gold := 25
	var max_health := 10
	var shop: Array = [{"name": "Lamp", "price": 12}, {"name": "Rope", "price": 3}]
	var items: Array[Item] = [Item.new("Map", 40), Item.new("Key", 2)]
	var prices := {"Oil": 4, "Salt": 1}
	var ages := {"Ada": 36, "Bo": 40, "Cy": 7}
	var rope := {"length": 12}
	var hero := Item.new("Ada", 7)
	var nobody: Item = null
	var count := 3
	var word := "a"
	var volume := 5:
		set(to): volume = mini(to, 8)
	var low: bool:
		get: return gold < 10
	var given := "the script's"
	var got := []

	func total() -> int: return shop.size() + items.size()
	func can_buy(price: int) -> bool: return price <= gold
	func buy(item: Dictionary) -> void:
		gold -= item.price
		shop.erase(item)
	func sell(item: Item, row: int) -> void: got.append([item, row])
	func drop(row: int) -> void: shop.remove_at(row)
	func take(what: String, many := 1) -> void: got.append([what, many])
	func edited() -> void: got.append([count, word])


## A page that gives a function its optional argument in one place and not in another, and in a third too many.
class Till extends RuinView:
	var gold := 5
	var got := []
	func money(n: int, after := "g") -> String: return "%d%s" % [n, after]
	func cost(n: int) -> String: return str(n)
	func buy(n: int, count := 1) -> void: got.append([n, count])


## Keeps what goes wrong in a script. Godot prints it and goes on with the next line, so no check would fail.
class ScriptErrors extends Logger:
	var said := PackedStringArray()
	## Ruin's own errors, which aren't a script's.
	var ruins := PackedStringArray()
	var one_at_a_time := Mutex.new()

	func _log_error(_function: String, file: String, line: int, code: String, rationale: String, _editor: bool,
			type: int, _backtraces: Array[ScriptBacktrace]) -> void:
		var text := rationale if rationale else code
		if type != ERROR_TYPE_SCRIPT:
			if text.begins_with("Ruin: "):
				one_at_a_time.lock()
				ruins.append(text)
				one_at_a_time.unlock()
			return
		one_at_a_time.lock()
		said.append("%s:%d: %s" % [file, line, text])
		one_at_a_time.unlock()


const PAGE := "res://pages/api-selftest.html"
const BOUND := """<p id=gold>{{gold}} gold</p>
	<div id=shop>{{for i in shop}}<i>{{i.name}} {{i.price}}{{i.price > gold ? '!' : ''}};</i>{{/for}}</div>
	<div id=tags>{{for t in tags}}<i>{{t}}</i>{{/for}}</div>
	<input id=sound type=checkbox checked='{{sound}}'>"""
const CALLS := """<p id=gold>{{money(gold)}}</p><p id=count>{{money(shop)}}</p>
	{{for i, at in shop}}<div><button id=buy on:activated="{{buy(i, at + 1)}}">{{i.name}}</button></div>{{/for}}"""
const OWN := """<p id=half>{{half(three)}} {{half(three_and_no_more)}} {{half(1 + 2)}}</p>
	<p id=weigh>{{for i in shop}}<i>{{weigh(i)}};</i>{{/for}}</p><p id=day>{{day}} {{prices.Oil}}</p>
	{{for i, row in shop}}<div><button id="{{'buy-' + i.name}}" on:activated="{{buy(i)}}">Buy</button>
	<button id="{{'look-' + i.name}}" on:activated="{{look(i.price, i.weight, i.kind, i.kind.of)}}">Look</button>
	<button id="{{'drop-' + i.name}}" on:activated="{{drop(row)}}">Drop</button></div>{{/for}}
	{{for n in numbers}}<i><button id="{{'n' + n}}" on:activated="{{pick(n)}}">{{n}}</button></i>{{/for}}"""
const SCRIPT := """<p id=gold>{{gold}}{{low ? ' low' : ''}}</p><p id=max>{{maxHealth}} {{total}} {{given}}</p>
	<div id=shop>{{for item, row in shop}}<p>{{item.name}}{{can_buy(item.price) ? '' : '!'}};<button id="{{'buy-' + item.name}}"
		on:activated="{{buy(item)}}"></button><button id="{{'drop-' + item.name}}" on:activated="{{drop(row)}}"></button></p>{{/for}}</div>
	<div id=items>{{for item, row in items}}<p>{{item.name}} {{item.price}} {{item.kind.of}};<button id="{{'sell-' + item.name}}"
		on:activated="{{sell(item, row)}}"></button></p>{{/for}}</div>
	<p id=counts>{{prices.length}} {{ages.length}} {{ages.Bo}} {{rope.length}}</p>
	<div id=prices>{{for entry in prices}}<p>{{entry.key}} {{entry.value}};<button id="{{'take-' + entry.key}}"
		on:activated="{{take(entry.key)}}"></button></p>{{/for}}</div>
	<p id=first>{{items.length}} {{items[0].name}} {{items[1].price}} {{items[2].name ?? 'none'}}
		<button id=sell-first on:activated="{{sell(items[1], items.length)}}"></button></p>
	<p id=hero>{{hero.name}} {{hero.kind.of}} {{nobody ? 'one' : 'none'}}{{nobody.name}}</p>
	<input id=count type=number value='{{count}}' on:edited="{{edited()}}"><input id=word value='{{word}}'>
	<input id=volume type=range min=0 max=10 value='{{volume}}'>
	{{for item, row in items}}<p><input id="{{'name-' + row}}" value="{{item.name}}"><input id="{{'price-' + row}}" type=number value="{{item.price}}"></p>{{/for}}
	{{for entry in prices}}<p><input id="{{'of-' + entry.key}}" type=number value="{{entry.value}}"></p>{{/for}}
	<input id=hero-name value="{{hero.name}}">"""
const EDITED := """{{for i, row in shop key i.name}}<p><input id="{{'name-' + row}}" value="{{i.name}}">
		<input id="{{'price-' + row}}" type=number value="{{i.price}}"><input id="{{'weight-' + row}}" type=number step=any value="{{i.weight}}">
		<input id="{{'of-' + row}}" value="{{i.kind.of}}"></p>{{/for}}
	{{for n, row in numbers}}<p><input id="{{'n-' + row}}" type=number value="{{n}}"></p>{{/for}}
	<input id=day value="{{today.day}}"><input id=oil type=number value="{{today.oil}}"><p id=names>{{for i in shop}}<i>{{i.name}} {{i.price}};</i>{{/for}}</p>"""

var checks := 0
var failures := 0
var heard := []
var played := false
var script_errors := ScriptErrors.new()


func _ready() -> void:
	# The window has no size with --headless, and Godot drops a mouse move outside it.
	get_window().size = Vector2i(1280, 720)
	OS.add_logger(script_errors)
	await play()
	OS.remove_logger(script_errors)
	# A script error stops it halfway, with no check that fails.
	check("it played to its end", played, true)
	check("no script error", script_errors.said, PackedStringArray())
	if failures == 0:
		print("RUIN API SELFTEST PASSED: %d checks" % checks)
	else:
		print("RUIN API SELFTEST FAILED: %d of %d checks" % [failures, checks])
	get_tree().quit(1 if failures else 0)


func check(what: String, got: Variant, want: Variant) -> void:
	checks += 1
	if typeof(got) != typeof(want) or got != want:
		failures += 1
		print("FAILED: %s: got %s, want %s" % [what, var_to_str(got), var_to_str(want)])


func money(value: Variant) -> String:
	return "%d %s" % [value.size(), value[0].name] if value is Array else "%d g" % value


## A script's variables and functions are its page's, and nothing says that one changed.
func a_script_is_its_page() -> void:
	var till := Till.new()
	till.load_html("""<p id=all>{{money(gold)}} {{money(gold, '!')}} {{cost(gold)}} {{cost(gold, 2)}} {{cost()}}</p>
		<button id=one on:activated="{{buy(gold)}}"></button><button id=two on:activated="{{buy(gold, 2)}}"></button>
		<button id=three on:activated="{{buy(gold, 2, 3)}}"></button>""")
	add_child(till)
	await frames()
	for id: String in ["one", "two", "three"]:
		till.activate_element(id)
	check("each call has its own arguments", [till.get_element_text("all").strip_edges(), till.got], ["5g 5! 5", [[5, 1], [5, 2]]])
	till.free()

	var view := Shop.new()
	view.set_data("given", "the game's")
	view.load_html(SCRIPT)
	add_child(view)
	await frames()
	check("a script's variables", [view.get_element_text("gold"), view.get_element_text("max")], ["25", "10 4 the game's"])
	check("its list", view.get_element_text("shop"), "Lamp;Rope;")
	check("its objects", view.get_element_text("items"), "Map 40 tool;Key 2 tool;")
	check("its dictionary", view.get_element_text("prices"), "Oil 4;Salt 1;")
	check("how many its dictionaries have", view.get_element_text("counts"), "2 3 40 12")
	check("places in its list", view.get_element_text("first").strip_edges(), "2 Map 2 none")
	check("one of them, and none", view.get_element_text("hero"), "Ada tool none")

	view.gold = 5
	view.items[1].price = 1
	view.hero.name = "Bo"
	await frames()
	check("they change by themselves", [view.get_element_text("gold"), view.get_element_text("shop"), view.get_element_text("items"),
		view.get_element_text("hero")], ["5 low", "Lamp!;Rope;", "Map 40 tool;Key 1 tool;", "Bo tool none"])

	var a_key: Item = view.items[1]
	view.activate_element("buy-Rope")
	view.activate_element("sell-Key")
	view.activate_element("take-Salt")
	check("its functions are the page's handlers", [view.gold, view.shop.size(), view.got[0], view.got[1]],
		[2, 1, [a_key, 1], ["Salt", 1]])
	# Another array altogether, before the page is drawn again.
	view.got.clear()
	view.items = [Item.new("Bell", 5), view.items[0], a_key] as Array[Item]
	view.shop = [{"name": "Bell", "price": 5}, view.shop[0]]
	view.activate_element("sell-Key")
	view.activate_element("drop-Lamp")
	check("what was pressed is what was drawn", [view.got, view.shop.size(), view.shop[0].name], [[[a_key, 2]], 1, "Bell"])
	await frames()

	view.got.clear()
	view.focus_element("count")
	key(KEY_END)
	key(KEY_7, "7".unicode_at(0))
	view.focus_element("word")
	key(KEY_END)
	key(KEY_B, "b".unicode_at(0))
	await frames()
	check("what's typed is in the variable first, and an int is still one", [view.got, view.word], [[[37, "a"]], "ab"])
	view.focus_element("volume")
	key(KEY_END)
	await frames()
	check("a setter has the last word", [view.volume, view.get_element_value("volume")], [8, 8.0])

	# An item's field, in the script's own object.
	var bells: Item = view.items[0]
	type_in(view, "name-0", KEY_S, "s")
	type_in(view, "price-0", KEY_1, "1")
	type_in(view, "hero-name", KEY_S, "s")
	check("a field of an item of its list", [bells.name, bells.price, is_same(view.items[0], bells), view.hero.name], ["Bells", 51, true, "Bos"])
	type_in(view, "of-Oil", KEY_2, "2")
	check("an entry of its dictionary", view.prices["Oil"], 42)
	await frames()
	check("and the page shows it", view.get_element_text("items").begins_with("Bells 51 "), true)

	# Another object, and then none.
	var game := GameState.new()
	view.bind_object(game)
	await frames()
	check("another object's", [view.get_element_text("gold"), view.get_element_text("shop")], ["99", "Lute;"])
	game.shop = [{"name": "Harp", "price": 2}, game.shop[0]]
	await frames()
	check("and what it changes", view.get_element_text("shop"), "Harp;Lute;")
	view.activate_element("buy-Lute")
	check("and its functions", game.bought, ["Lute"])
	view.bind_object(null)
	await frames()
	check("and nobody's", [view.get_element_text("gold"), view.get_element_text("shop")], ["", ""])
	view.queue_free()


## A function and a handler are given what `set_data` was: the same Dictionary, and an int that's still one.
func the_games_own_values(view: Hud) -> void:
	var lamp := {"name": "Lamp", "price": 12, "weight": 2.0, "kind": {"of": "light"}}
	var rope := {"name": "Rope", "price": 3, "weight": 1.5, "kind": {"of": "tool"}}
	var bell := {"name": "Bell", "price": 5, "weight": 1.0, "kind": {"of": "tool"}}
	var shop: Array[Dictionary] = [lamp, rope]
	var by_price := {12: "twelve", 3: "three"}
	view.load_html(OWN)
	view.set_data("shop", shop)
	view.set_data("three", 3)
	view.set_data("three_and_no_more", 3.0)
	view.set_data("day", &"Monday")
	var prices: Dictionary[String, int] = {"Oil": 4}
	view.set_data("prices", prices)
	view.set_data("numbers", PackedInt32Array([7, 8]))
	view.set_function("half", func(n): return n / 2)
	view.set_function("weigh", func(item): return "same" if is_same(item, lamp) or is_same(item, rope) else "another")
	view.set_handler("buy", func(item): heard.append(item); shop.erase(item))
	view.set_handler("look", func(price, weight, kind, of):
		heard.append([by_price.get(price), typeof(weight) == TYPE_FLOAT, is_same(kind, lamp.kind), of]))
	view.set_handler("drop", func(row): heard.append(row))
	view.set_handler("pick", func(n): heard.append(n))
	await frames()
	check("an int is divided as one, and a float isn't", view.get_element_text("half"), "1 1.5 1")
	check("a function gets the game's own Dictionary", view.get_element_text("weigh"), "same;same;")
	check("a StringName, and a Dictionary that says its types", view.get_element_text("day"), "Monday 4")
	var own: Array = view.get_data("shop")
	check("get_data", [is_same(own, shop), view.get_data("three"), view.get_data("three_and_no_more"), view.get_data("day")],
		[true, 3, 3.0, &"Monday"])
	heard.clear()
	view.activate_element("look-Lamp")
	view.activate_element("n8")
	check("a handler gets what they are", heard, [["twelve", true, true, "light"], ["activated", "look-Lamp"], 8, ["activated", "n8"]])

	# The game changes its list between two frames, with set_data and without.
	heard.clear()
	shop.push_front(bell)
	view.activate_element("drop-Rope")
	view.set_data("shop", shop)
	view.activate_element("drop-Lamp")
	view.activate_element("buy-Rope")
	view.activate_element("buy-Rope")
	view.activate_element("drop-Rope")
	heard = heard.filter(func(h): return h is not Array)
	check("what was pressed is what was drawn", [heard.size(), heard.slice(0, 2)], [3, [2, 1]])
	check("and erases itself, once", [is_same(heard[2], rope), shop.map(func(i): return i.name)], [true, ["Bell", "Lamp"]])

	# A list that's made anew each time has no Dictionary of before.
	view.set_data("shop", [lamp, rope])
	await frames()
	heard.clear()
	view.set_data("shop", [bell.duplicate(true), lamp.duplicate(true), rope.duplicate(true)])
	view.activate_element("drop-Rope")
	view.set_data("shop", [bell.duplicate(true)])
	view.activate_element("drop-Rope")
	check("by what it says", heard.filter(func(h): return h is not Array), [2])

	# The key alone says which was pressed, whatever else has changed. Without one, another among the same is another.
	const KEYED := """{{for i, row in shop%s}}<p><button id="{{'drop-' + i.name}}" on:activated="{{drop(row)}}">{{i.price}}</button></p>{{/for}}"""
	for key in ["", ' key i.name']:
		view.load_html(KEYED % key)
		view.set_data("shop", [lamp, rope])
		await frames()
		heard.clear()
		view.set_data("shop", [lamp, {"name": "Rope 2", "price": 3, "weight": 1.5, "kind": {"of": "tool"}}])
		view.activate_element("drop-Rope")
		view.set_data("shop", [bell, lamp, {"name": "Rope", "price": 99}])
		view.activate_element("drop-Rope")
		check("which was pressed, %s" % key, heard.filter(func(h): return h is not Array), [2] if key else [])

	# One that a function makes of the whole Dictionary goes by the Dictionary, or by one that says the same.
	view.set_function("id_of", func(item): return item.name)
	var cord := {"name": "Cord", "price": 3}
	view.load_html(KEYED % ' key id_of(i)')
	view.set_data("shop", [lamp, cord])
	await frames()
	heard.clear()
	cord.price = 99
	view.activate_element("drop-Cord")
	view.set_data("shop", [lamp, {"name": "Cord 2", "price": 3}])
	view.activate_element("drop-Cord")
	view.set_data("shop", [{"name": "Cord 2", "price": 3}])
	view.activate_element("drop-Cord")
	view.set_data("shop", [{"name": "Cord", "price": 3}])
	view.activate_element("drop-Cord")
	check("which was pressed, by the whole", heard.filter(func(h): return h is not Array), [1, 0])


## What's typed in a part of what `set_data` was given is in the game's own, and an int is still one.
func typed_in_a_part(view: Hud) -> void:
	var lamp := {"name": "Lamp", "price": 12, "weight": 2.0, "kind": {"of": "light"}}
	var rope := {"name": "Rope", "price": 3, "weight": 1.5, "kind": {"of": "tool"}}
	var shop: Array[Dictionary] = [lamp, rope]
	var today := {"day": &"Monday", "oil": 4}
	view.load_html(EDITED)
	view.set_data("shop", shop)
	view.set_data("numbers", PackedInt32Array([7, 8]))
	view.set_data("today", today)
	await frames()
	type_in(view, "price-1", KEY_4, "4")
	type_in(view, "weight-1", KEY_5, "5")
	type_in(view, "of-1", KEY_S, "s")
	check("a field of an item", rope, {"name": "Rope", "price": 34, "weight": 1.55, "kind": {"of": "tools"}})
	shop.reverse()
	view.set_data("shop", shop)
	type_in(view, "name-1", KEY_Y, "y")
	check("the item that it was drawn for", [rope.name, lamp.name], ["Ropey", "Lamp"])
	type_in(view, "oil", KEY_2, "2")
	type_in(view, "n-1", KEY_9, "9")
	type_in(view, "day", KEY_S, "s")
	check("a record's fields, and what a StringName is", today, {"day": &"Mondays", "oil": 42})
	check("a packed array, which is a copy", view.get_data("numbers"), PackedInt32Array([7, 89]))
	await frames()
	check("the rest of the page shows it", view.get_element_text("names"), "Ropey 34;Lamp 12;")
	rope.price = 1
	view.set_data("shop", shop)
	await frames()
	check("the game has the last word", view.get_element_text("names"), "Ropey 1;Lamp 12;")
	await typed_in_a_list_in_a_list(view)


## Ada has an axe, a bow and a cup, and the game changes her bag before what the user did is looked at.
func typed_in_a_list_in_a_list(view: Hud) -> void:
	const PARTY := """{{for h in heroes%s}}<div>{{for i, row in h.bag%s}}<p><input id="{{h.name + '-' + i.name}}" type=number value="{{i.count}}">
		<button id="{{'drop-' + h.name + '-' + i.name}}" on:activated="{{drop(i)}}"></button>
		<button id="{{'row-' + h.name + '-' + i.name}}" on:activated="{{drop(row)}}"></button></p>{{/for}}
		{{for n, row in h.luck}}<input id="{{h.name + '-luck-' + row}}" type=number value="{{n}}">{{/for}}</div>{{/for}}"""
	for keys: Array in [["", ""], [" key h.name", " key i.name"]]:
		for how: String in ["as it was", "reversed", "both reversed", "gone", "emptied"]:
			var bags := [0, 1].map(func(_h): return [["axe", 1], ["bow", 2], ["cup", 3]].map(func(i): return {"name": i[0], "count": i[1]}))
			var heroes := [{"name": "Ada", "bag": bags[0], "luck": [4, 5]}, {"name": "Bo", "bag": bags[1], "luck": [6]}]
			var axe: Dictionary = bags[0][0]
			view.load_html(PARTY % keys)
			view.set_data("heroes", heroes)
			await frames()
			heard.clear()
			match how:
				"reversed": bags[0].reverse()
				"both reversed":
					bags[0].reverse()
					heroes.reverse()
				"gone": bags[0].erase(axe)
				"emptied": bags[0].clear()
			view.activate_element("drop-Ada-axe")
			view.activate_element("row-Ada-axe")
			type_in(view, "Ada-axe", KEY_7, "7")
			type_in(view, "Ada-luck-1", KEY_9, "9")
			await frames()
			var gone := how in ["gone", "emptied"]
			check("the axe has it, %s%s" % [how, keys[1]], axe.count, 1 if gone else 17)
			var others: Array = (bags[0] + bags[1]).filter(func(i): return not is_same(i, axe))
			var counts := {"gone": [2, 3, 1, 2, 3], "emptied": [1, 2, 3], "as it was": [2, 3, 1, 2, 3]}
			check("and nothing else, %s%s" % [how, keys[1]], others.map(func(i): return i.count), counts.get(how, [3, 2, 1, 2, 3]))
			var of_ada: Dictionary = heroes.filter(func(h): return h.name == "Ada")[0]
			check("a number in a list of hers, %s%s" % [how, keys[1]], of_ada.luck, [4, 59])
			var pressed := heard.filter(func(h): return h is not Array)
			var place := 0 if how == "as it was" else 2
			check("what was pressed, %s%s" % [how, keys[1]], [pressed.size(), pressed], [0, []] if gone else [2, [axe, place]])

	# One place of a list is the item that was shown there.
	for how: String in ["as it was", "reversed", "gone", "emptied"]:
		var axe := {"name": "axe", "count": 1}
		var bow := {"name": "bow", "count": 2}
		var bag := [axe, bow]
		view.load_html("""<input id=n type=number value="{{hero.bag[0].count}}"><button id=b on:activated="{{drop(hero.bag[0])}}"></button>""")
		view.set_data("hero", {"bag": bag})
		await frames()
		heard.clear()
		match how:
			"reversed": bag.reverse()
			"gone": bag.erase(axe)
			"emptied": bag.clear()
		view.activate_element("b")
		type_in(view, "n", KEY_8, "8")
		await frames()
		var gone := how in ["gone", "emptied"]
		check("a place typed in, " + how, [axe.count, bow.count], [1 if gone else 18, 2])
		check("a place pressed, " + how, heard.filter(func(h): return h is not Array), [] if gone else [axe])


func type_in(view: RuinView, id: String, code: Key, letter: String) -> void:
	view.focus_element(id)
	key(KEY_END)
	key(code, letter.unicode_at(0))


## An element in a variable: it's a name, so it outlives its page, and what it names is looked up each time.
func elements_to_keep() -> void:
	script_errors.ruins.clear()
	var view := RuinView.new()
	view.gpu = false
	var play := view.get_element("play")
	var potion := view.get_row("shop", "potion")
	check("before there's a page", [play.exists(), potion.exists()], [false, false])
	const KEPT := """<button id=play class=big title=Go>Play</button><input id=name value=Ada><input id=sound type=checkbox>
		<p id=bar></p><ul id=shop>{{for i in shop key i.id}}<li>{{i.name}} {{i.price}}</li>{{/for}}</ul>"""
	view.load_html(KEPT)
	view.set_data("shop", [{"id": "rope", "name": "Rope", "price": 3}, {"id": "potion", "name": "Potion", "price": 5}, {"id": 7.0, "name": "Map", "price": 9}])
	add_child(view)
	await frames()
	var pressed := []
	# A handler that uses the element that's being activated.
	view.activated.connect(func(id): play.text = "Pressed"; pressed.append(id))
	check("an element", [play.exists(), play.text, play.rect == view.get_element_rect("play"), play.rect.has_area()], [true, "Play", true, true])
	play.text = "Resume"
	check("its text", view.get_element_text("play"), "Resume")
	check("its classes", [play.has_class("big"), play.set_class("on"), play.has_class("on"), play.set_class("on", false), play.has_class("on")],
		[true, true, true, true, false])
	check("its attributes", [play.get_attribute("title"), play.set_attribute("title", "Run"), play.get_attribute("title"),
		play.remove_attribute("title"), play.has_attribute("title"), play.get_attribute("title")], ["Go", true, "Run", true, false, ""])
	check("it's clicked", [play.activate(), pressed, play.text], [true, ["play"], "Pressed"])
	var named := view.get_element("name")
	var sound := view.get_element("sound")
	named.value = "Bo"
	sound.value = true
	check("values", [named.value, sound.value, play.value], ["Bo", true, null])
	check("it's focused", [named.focus(), view.get_focused_element()], [true, "name"])
	var bar := view.get_element("bar")
	check("what's in it", [bar.set_html("<b>1</b>"), bar.append_html("<i>2</i>"), bar.text, bar.set_style("width", "50%"), bar.get_attribute("style")],
		[true, true, "12", true, "width: 50%"])

	check("a row", [potion.text, view.get_row("shop", 7).text, view.get_element_text("shop rope")], ["Potion 5", "Map 9", "Rope 3"])
	check("a row's class", [potion.set_class("sold"), potion.has_class("sold")], [true, true])
	view.set_data("shop", [{"id": "potion", "name": "Potion", "price": 6}, {"id": "rope", "name": "Rope", "price": 3}])
	await frames()
	check("it follows its item", [potion.text, potion.has_class("sold")], ["Potion 6", true])
	check("no Ruin errors", script_errors.ruins, PackedStringArray())

	view.load_html(KEPT)
	await frames()
	play.text = "Again"
	check("the page is opened again", [view.get_element_text("play"), potion.text, potion.has_class("sold")], ["Again", "Potion 6", false])
	check("it's removed", [play.remove(), play.exists()], [true, false])
	check("no more errors", script_errors.ruins, PackedStringArray())

	play.text = "x"
	check("one that isn't there", [play.text, play.value, play.rect, play.activate()], ["", null, Rect2(), false])
	view.set_data("shop", [])
	await frames()
	check("nor a row", potion.set_class("on"), false)
	bar.value = 1
	view.free()
	check("nor its view", [bar.exists(), bar.text], [false, ""])
	var no_play := "Ruin: the page has no element with the id \"play\""
	check("each says so", script_errors.ruins, PackedStringArray([no_play, no_play, no_play, no_play, no_play,
		"Ruin: the page has no row with the key \"potion\" in \"shop\"",
		"Ruin: \"bar\" isn't a form control, so it has no value to set", "Ruin: the view of \"bar\" was freed"]))
	script_errors.ruins.clear()


## A page read aloud: `spoken` has what a screen reader would say of it. The project leaves Godot's text to speech off.
func it_reads_aloud() -> void:
	var view := RuinView.new()
	view.gpu = false
	view.read_aloud = true
	var said := []
	view.spoken.connect(func(text, interrupts, language): said.append([text, interrupts, language]))
	view.load_html("<html lang=en><title>Pause</title><button id=resume>Resume</button><input id=music type=checkbox aria-label=Music>")
	add_child(view)
	view.size = Vector2(300, 200)
	await frames(3)
	check("a page says its title", said, [["Pause", true, "en"]])
	said.clear()
	view.focus_element("resume")
	await frames()
	check("and what has the focus", said, [["Resume, button", true, "en"]])
	said.clear()
	check("a word of its own", [view.set_voice_word("button", "Knopf"), view.set_voice_word("no such word", "x")], [true, false])
	check("which is one of these", view.get_voice_words().has("button"), true)
	view.read_focus()
	check("where am I?", said.map(func(s): return s[0]), ["Resume, Knopf"])
	said.clear()
	view.read_page()
	check("the whole page", said.map(func(s): return s[0]), ["Pause", "Resume, Knopf", "Music, check box, not checked"])
	said.clear()
	view.read_aloud = false
	view.focus_element("music")
	await frames()
	check("not when it's off", said, [])
	view.queue_free()


## A page's words are the project's translations, found by their keys, as in a CSV, or by the words themselves, as in a PO file.
func it_speaks_the_players_language() -> void:
	var was := TranslationServer.get_locale()
	var german := Translation.new()
	german.locale = "de"
	german.add_message("title", "Einstellungen")
	german.add_message("gold", "{count} Gold")
	german.add_message("search.placeholder", "Suchen")
	german.add_message("button", "Knopf")
	var arabic := Translation.new()
	arabic.locale = "ar"
	arabic.add_message("Settings", "الإعدادات", "title")
	arabic.add_plural_message("{count} coin", ["بلا", "واحدة", "اثنتان", "{count} قطع", "{count} قطعة", "{count} قطعة نقدية"], "coins")
	arabic.add_message("button", "زر", "Ruin")
	for translation: Translation in [german, arabic]:
		TranslationServer.add_translation(translation)

	var view := RuinView.new()
	view.gpu = false
	view.load_html("""<html id=h lang=en><h1 id=title>{{t('title', 'Settings')}}</h1><p id=own>{{t('own', "As it's written")}}</p>
		<p id=gold>{{t('gold', '{count} gold', count: 5)}}</p><input id=search placeholder="{{t_attr('search', 'placeholder', 'Search')}}">
		<p id=coins>{{t('coins', '{count} coin', plural: '{count} coins', count: 1)}}|{{t('coins', '{count} coin', plural: '{count} coins', count: 3)}}</p>
		<button id=ok>OK</button></html>""")
	add_child(view)
	view.size = Vector2(300, 200)
	var said := []
	view.spoken.connect(func(text, _interrupts, _language): said.append(text))
	var shows := func(what: String, title: String, gold: String, search: String, coins: String, page: Array, button: String) -> void:
		await frames(3)
		check(what, [view.get_element_text("title"), view.get_element_text("gold"), view.get_element_attribute("search", "placeholder"),
			view.get_element_text("coins"), view.get_element_text("own")], [title, gold, search, coins, "As it's written"])
		check(what + ", as the page says", [view.get_element_attribute("h", "lang"), view.get_element_attribute("h", "dir")], page)
		said.clear()
		view.focus_element("ok")
		view.read_focus()
		check(what + ", Ruin's own words", said.back() if said else "", "OK, " + button)
	await shows.call("a language the game isn't in", "Settings", "5 gold", "Search", "1 coin|3 coins", ["en", ""], "button")
	TranslationServer.set_locale("de_AT")
	await shows.call("words by their keys", "Einstellungen", "5 Gold", "Suchen", "1 coin|3 coins", ["de-AT", "ltr"], "Knopf")
	TranslationServer.set_locale("ar")
	await shows.call("words by the page's own", "الإعدادات", "5 gold", "Search", "واحدة|3 قطع", ["ar", "rtl"], "زر")
	view.auto_translate_mode = Node.AUTO_TRANSLATE_MODE_DISABLED
	await shows.call("a page that isn't translated", "Settings", "5 gold", "Search", "1 coin|3 coins", ["en", ""], "button")
	view.queue_free()
	for translation: Translation in [german, arabic]:
		TranslationServer.remove_translation(translation)
	TranslationServer.set_locale(was)


func frames(n := 2) -> void:
	for i in n:
		await get_tree().process_frame


func click(at: Vector2) -> void:
	var move := InputEventMouseMotion.new()
	move.position = at
	get_viewport().push_input(move)
	for down in [true, false]:
		var event := InputEventMouseButton.new()
		event.button_index = MOUSE_BUTTON_LEFT
		event.pressed = down
		event.position = at
		get_viewport().push_input(event)


func key(code: Key, unicode := 0) -> void:
	for down in [true, false]:
		var event := InputEventKey.new()
		event.keycode = code
		event.physical_keycode = code
		event.unicode = unicode if down else 0
		event.pressed = down
		get_viewport().push_input(event)


func play() -> void:
	var view := Hud.new()
	view.gpu = false
	view.page = PAGE
	# Before it's in the tree.
	check("it opens when it's first used", view.set_element_text("count", "Early"), true)
	view.activated.connect(func(id): heard.append(["activated", id]))
	view.value_changed.connect(func(id, value): heard.append(["value_changed", id, value]))
	view.submitted.connect(func(id, value): heard.append(["submitted", id, value]))
	view.element_focused.connect(func(id): heard.append(["element_focused", id]))
	view.scene_clicked.connect(func(id, node): heard.append(["scene_clicked", id, node]))
	view.page_loaded.connect(func(): heard.append(["page_loaded"]))
	add_child(view)
	view.position = Vector2(100, 50)
	view.size = Vector2(600, 500)
	await frames(3)
	check("page_loaded", heard, [["page_loaded"]])
	check("diagnostics", view.get_diagnostics(), "")
	check("its place", view.get_element_rect("go"), Rect2(10, 10, 200, 30))
	check("no place", view.get_element_rect("nothing"), Rect2())

	check("text", view.get_element_text("count"), "Early")
	check("text among elements", view.get_element_text("go"), "Go now")
	check("text into an empty element", view.set_element_text("empty", "1 < 2 &amp;"), true)
	check("text as it was given", view.get_element_text("empty"), "1 < 2 &amp;")
	check("the same text again", view.set_element_text("empty", "1 < 2 &amp;"), true)
	check("no element", view.set_element_text("nothing", "x"), false)
	var picture := ImageTexture.create_from_image(Image.create_empty(2, 2, false, Image.FORMAT_RGBA8))
	view.set_image_texture("picture.png", picture, RuinView.TRANSPARENT)
	# As games said it before it had a name.
	view.set_image_texture("picture.png", picture, true)
	view.set_image_texture("picture.png", null)
	check("has_element", [view.has_element("go"), view.has_element("nothing")], [true, false])
	check("class", [view.has_element_class("go", "big"), view.has_element_class("go", "bi")], [true, false])
	view.set_element_class("go", "on", true)
	view.set_element_class("go", "big", false)
	check("classes", [view.has_element_class("go", "big"), view.has_element_class("go", "on")], [false, true])
	check("attribute", view.get_element_attribute("count", "data-n"), "1")
	view.set_element_attribute("count", "data-n", "2")
	check("set attribute", view.get_element_attribute("count", "data-n"), "2")
	view.remove_element_attribute("count", "data-n")
	check("no attribute", view.has_element_attribute("count", "data-n"), false)
	view.set_element_style("bar", "width", "120px")
	check("style", view.get_element_attribute("bar", "style"), "color: red; width: 120px")
	check("style again", view.set_element_style("bar", "width", "120px"), true)
	view.set_element_style("bar", "width", "")
	check("a style taken away", view.get_element_attribute("bar", "style"), "color: red")
	view.set_element_style("bar", "width", "120px")

	var ball := "<scene><camera eye='0 0 6'/><group name='pair'><sphere name='ball' center='0 0 0' radius='1' fill='red'/>" \
			+ "<sphere center='5 0 0' radius='0.4' fill='white'/></group></scene>"
	check("a scene", [view.set_element_scene("stage", ball), view.set_element_scene("nothing", ball)], [true, false])
	check("a scene without problems", view.get_diagnostics(), "")
	await frames()
	var middle := Vector2(270, 60)
	check("its node at a place", view.get_scene_node_at("stage", middle), "ball")
	check("none at another", view.get_scene_node_at("stage", Vector2(225, 15)), "")
	check("a node's property", [view.set_scene_property("stage", "ball", "fill", "blue"),
			view.set_scene_property("stage", "nothing", "fill", "blue")], [true, false])
	check("a node's place", view.set_scene_transform("stage", "ball", Transform3D(Basis.IDENTITY, Vector3(-5, 0, 0))), true)
	await frames()
	check("a node that moved", view.get_scene_node_at("stage", middle), "")
	check("a camera", view.set_element_camera("stage", Vector3(5, 0, 6), Vector3(5, 0, 0)), true)
	await frames()
	check("a node without a name is its group's", view.get_scene_node_at("stage", middle), "pair")
	heard.clear()
	click(view.position + middle)
	check("a click on it", heard, [["scene_clicked", "stage", "pair"]])
	heard = [["page_loaded"]]
	check("no scene", view.set_element_scene("stage", ""), true)
	check("none there any more", view.get_scene_node_at("stage", middle), "")

	check("a field's value", view.get_element_value("name"), "Ada")
	check("a checkbox's", view.get_element_value("sound"), false)
	check("a slider's", view.get_element_value("volume"), 5.0)
	check("a select's", view.get_element_value("class"), "mage")
	check("no value", view.get_element_value("count"), null)
	view.set_element_value("name", "Grace")
	view.set_element_value("sound", true)
	view.set_element_value("volume", 7.5)
	view.set_element_value("class", "rogue")
	check("values", ["name", "sound", "volume", "class"].map(view.get_element_value), ["Grace", true, 7.5, "rogue"])
	check("a value where there's none", view.set_element_value("count", "x"), false)
	view.set_element_value("sound", false)
	await frames()
	check("style is laid out", view.get_element_rect("bar").size.x, 120.0)
	check("the game's changes aren't the user's", heard, [["page_loaded"]])

	heard.clear()
	click(view.position + Vector2(20, 20))
	await frames()
	check("a click", heard.has(["activated", "go"]), true)
	check("Godot's focus follows it", view.has_focus(), true)
	heard.clear()
	click(view.position + Vector2(20, 185))
	check("a checkbox", heard.has(["value_changed", "sound", true]), true)
	click(view.position + Vector2(150, 145))
	await frames()
	check("the field has the focus", view.get_focused_element(), "name")
	heard.clear()
	key(KEY_END)
	key(KEY_X, "x".unicode_at(0))
	key(KEY_ENTER)
	check("typing and Enter", heard, [["value_changed", "name", "Gracex"], ["submitted", "name", "Gracex"]])
	check("hit", view.get_element_at(Vector2(20, 20)), "go")
	check("hit nothing", view.get_element_at(Vector2(500, 450)), "")

	heard.clear()
	check("activate", view.activate_element("go"), true)
	check("activated", heard, [["activated", "go"]])
	check("activate text", view.activate_element("count"), false)
	check("focus", [view.focus_element("volume"), view.get_focused_element()], [true, "volume"])
	check("focus text", view.focus_element("count"), false)
	view.scroll_to_element("last")
	await frames()
	check("scrolled", view.get_element_rect("last"), Rect2(10, 320, view.get_element_rect("last").size.x, 30))

	view.set_element_html("list", "<div id=a>A</div>")
	view.append_element_html("list", "<div id=b>B</div>")
	check("html", view.get_element_text("list"), "AB")
	check("remove", [view.remove_element("a"), view.has_element("a"), view.has_element("b")], [true, false, true])
	view.set_stylesheet("game", "#bar { height: 25px }")
	await frames()
	check("style sheet", view.get_element_rect("bar").size.y, 25.0)
	check("text fields", [view.set_text_fields(32.0, 16.0, 48.0), view.set_text_fields(32.0, 16.0, 1.0), view.set_text_fields(48.0)], [true, false, true])
	await frames()

	# What the page drew, as shapes.
	var shapes := view.get_shapes()
	var bar := -1
	var letter := -1
	for i in shapes.size():
		if shapes[i].id == "bar" and shapes[i].kind == "box":
			bar = i
		if letter < 0 and shapes[i].id == "go" and shapes[i].kind == "letter":
			letter = i
	check("a box and a letter", [bar >= 0, letter >= 0], [true, true])
	var square: Array = view.get_shape_outline(bar).curves
	check("a box's outline", [square.size(), square[0].point_count, square[0].get_baked_length()], [1, 5, 290.0])
	check("on the page", shapes[bar].transform * square[0].get_point_position(0), view.get_element_rect("bar").position)
	check("its color", shapes[bar].color.to_html(), "cc3333ff")
	check("isn't cut off", shapes[bar].clip, null)
	var g: Dictionary = view.get_shape_outline(letter)
	check("filled", [g.stroke, g.even_odd], [0.0, false])
	var inside := true
	for point in shapes[letter].transform * g.curves[0].tessellate():
		inside = inside and view.get_element_rect("go").has_point(point)
	check("a letter is in its button", inside, true)
	check("no such shape", view.get_shape_outline(shapes.size()), {})

	# What the page's markup reads.
	view.load_html(BOUND)
	check("a name no page can read", view.set_data("no good", 1), false)
	check("set_data", view.set_data("gold", 25), true)
	view.set_data("shop", [{"name": "Lamp", "price": 12}, {"name": &"Map", "price": 40.5}])
	view.set_data("tags", PackedStringArray(["a", "b"]))
	view.set_data("sound", false)
	await frames()
	check("a value", view.get_element_text("gold"), "25 gold")
	check("a list", view.get_element_text("shop"), "Lamp 12;Map 40.5!;")
	check("a list of texts", view.get_element_text("tags"), "ab")
	heard.clear()
	view.value_changed.connect(func(_id, _value): heard.append(view.get_data("sound")), CONNECT_ONE_SHOT)
	view.activate_element("sound")
	check("a control writes its value before the game hears of it", heard, [["value_changed", "sound", true], true])
	view.set_data("shop", [{"name": "Rope", "price": 3}])
	view.set_data("gold", 2)
	await frames()
	check("changed", [view.get_element_text("gold"), view.get_element_text("shop")], ["2 gold", "Rope 3!;"])
	check("get_data", view.get_data("shop"), [{"name": "Rope", "price": 3}])
	check("no such value", view.get_data("nothing"), null)
	view.reload()
	await frames()
	check("the values stay", view.get_element_text("gold"), "2 gold")
	view.load_html(CALLS)
	check("set_function", view.set_function("money", money), true)
	check("Ruin's own functions", view.set_function("round", money), false)
	check("set_handler", view.set_handler("buy", func(item, n): heard.append([item, n, view.set_data("gold", 1)])), true)
	await frames()
	check("a function", view.get_element_text("gold"), "2 g")
	check("a function of a list", view.get_element_text("count"), "1 Rope")
	heard.clear()
	view.activate_element("buy")
	check("a handler, then the signal", heard, [[{"name": "Rope", "price": 3}, 1, true], ["activated", "buy"]])
	await frames()
	check("a handler's change", view.get_element_text("gold"), "1 g")
	# The page shows it of a list too.
	view.set_function("money", func(n): return "%d in all" % n.size() if n is Array else "%d s" % n)
	await frames()
	check("another function", [view.get_element_text("gold"), view.get_element_text("count")], ["1 s", "1 in all"])
	await the_games_own_values(view)
	await typed_in_a_part(view)
	await a_script_is_its_page()
	await elements_to_keep()
	await it_reads_aloud()
	await it_speaks_the_players_language()
	view.page = PAGE
	await frames()

	# A handler that calls back in, and opens another page while the first one's event is being told.
	view.activated.connect(func(_id): view.load_html("<p id=other>Other</p>"), CONNECT_ONE_SHOT)
	click(view.position + Vector2(20, 20))
	check("load_html", view.get_element_text("other"), "Other")
	await frames()
	check("reload keeps the markup", [view.reload(), view.has_element("other")], [true, true])
	view.page = PAGE
	check("the file again", view.has_element("go"), true)

	# While the game is made, a page opens again when its style sheet is saved, with what the player typed.
	var saved := func(file: String, text: String) -> void: FileAccess.open(file, FileAccess.WRITE).store_string(text)
	saved.call("user://live.css", "#box { height: 10px }")
	saved.call("user://live.html", "<link rel=stylesheet href=live.css><div id=box></div><input id=typed>")
	view.page = "user://live.html"
	view.set_element_value("typed", "Ada")
	await frames()
	check("a page of the player's folder", view.get_element_rect("box").size.y, 10.0)
	heard.clear()
	saved.call("user://live.css", "#box { height: 30px }")
	await get_tree().create_timer(1.2).timeout
	check("its style sheet saved", [view.get_element_rect("box").size.y, view.get_element_value("typed"), heard],
		[30.0, "Ada", [["page_loaded"]]])
	view.page = PAGE
	await frames()
	heard.clear()

	# An input method composes in the field, which has none of it until it's typed. As DisplayServer tells it, which has no
	# input method without a window.
	var typed: String = view.get_element_value("name")
	click(view.position + Vector2(150, 145))
	key(KEY_END)
	view.call("_compose", "ni", 2)
	await frames()
	check("what's composed isn't typed yet", view.get_element_value("name"), typed)
	key(KEY_NONE, "你".unicode_at(0))
	view.call("_compose", "", 0)
	await frames()
	check("what's committed is, in its place", view.get_element_value("name"), typed + "你")
	key(KEY_BACKSPACE)
	await frames()
	check("and is one character", view.get_element_value("name"), typed)

	# A console's keyboard, on the page under the field: a click on a key types, and the field keeps the focus.
	view.on_screen_keyboard = true
	# Long enough after the click above that the next isn't a double click, which would select what's typed.
	await get_tree().create_timer(0.6).timeout
	click(view.position + Vector2(150, 145))
	await frames(3)
	click(view.position + Vector2(300, 220))
	await frames()
	check("Ruin's keyboard types", view.get_element_value("name"), "Adau")
	view.on_screen_keyboard = false
	await frames()
	var before: String = view.get_element_value("name")
	click(view.position + Vector2(300, 220))
	await frames()
	check("and is gone", view.get_element_value("name"), before)

	# Over nothing: the first one still leaves what was under the mouse, which is the page's.
	for x in [500, 510]:
		var move := InputEventMouseMotion.new()
		move.position = view.position + Vector2(x, 450)
		get_viewport().push_input(move)
	view.zoom = 2.0
	await frames()
	check("zoom", view.get_element_rect("go"), Rect2(20, 20, 400, 60))
	await frames()
	for call in ["ready", "process", "draw", "gui_input", NOTIFICATION_READY, Control.NOTIFICATION_RESIZED]:
		check("the script's own %s" % call, view.calls.has(call), true)
	check("nothing of Ruin's among the children", view.get_child_count(), 0)
	view.queue_free()

	# What the scene chose stays.
	var still := RuinView.new()
	still.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(still)
	check("mouse_filter", still.mouse_filter, Control.MOUSE_FILTER_IGNORE)
	check("no page", [still.is_page_loaded(), still.reload(), still.has_element("go")], [false, false, false])
	await frames()
	still.free()
	await touch()
	played = true


## A finger, as the system gives it to Godot, which makes a mouse of the first one too.
func finger(index: int, at: Vector2, down: bool) -> void:
	var event := InputEventScreenTouch.new()
	event.index = index
	event.position = at
	event.pressed = down
	Input.parse_input_event(event)


func drag(index: int, at: Vector2) -> void:
	var event := InputEventScreenDrag.new()
	event.index = index
	event.position = at
	Input.parse_input_event(event)


## The page's touch controls play the game's own input actions, two fingers at once.
func touch() -> void:
	var jump := InputEventJoypadButton.new()
	jump.button_index = JOY_BUTTON_A
	InputMap.add_action("test_jump")
	InputMap.action_add_event("test_jump", jump)
	var ahead := InputEventJoypadMotion.new()
	ahead.axis = JOY_AXIS_LEFT_Y
	ahead.axis_value = -1.0
	InputMap.add_action("test_ahead", 0.1)
	InputMap.action_add_event("test_ahead", ahead)

	var view := RuinView.new()
	view.gpu = false
	view.zoom = 2.0
	view.position = Vector2(100, 50)
	view.size = Vector2(1000, 600)
	view.load_html("""<body style="margin: 0"><style>div { position: absolute; top: 0; width: 100px; height: 100px }</style>
		<div id=stick touch-control=left-stick touch-dead-zone=0></div>
		<style>:root:state(touch-away) #away { width: 7px }</style><i id=away style="display: block; height: 1px"></i>
		<div id=jump style="left: 150px" touch-control="south right-trigger"></div>
		<div id=area style="left: 300px" touch-control="look gestures"></div>""")
	add_child(view)
	var got := []
	view.tapped.connect(func(id, at, count): got.append([id, at, count]))
	view.pinched.connect(func(id, _pan, scale, _degrees): got.append([id, snappedf(scale, 0.01)]))
	await frames(3)
	var at := func(x: float, y: float) -> Vector2: return view.position + Vector2(x, y) * 2
	finger(0, at.call(50, 50), true)
	drag(0, at.call(50, 25))
	finger(1, at.call(200, 50), true)
	await frames()
	check("the action is pressed", Input.is_action_pressed("test_jump"), true)
	check("the action's strength, past its dead zone", snappedf(Input.get_action_strength("test_ahead"), 0.01), 0.44)
	check("polled", [Input.get_joy_axis(0, JOY_AXIS_LEFT_Y), Input.get_joy_axis(0, JOY_AXIS_TRIGGER_RIGHT)], [-0.5, 1.0])
	check("the stick on the page", view.get_element_at(Vector2(100, 100)), "stick")
	finger(1, at.call(200, 50), false)
	await frames()
	check("one finger lifts", [Input.is_action_pressed("test_jump"), Input.get_joy_axis(0, JOY_AXIS_LEFT_Y)], [false, -0.5])
	finger(0, at.call(50, 25), false)
	await frames()
	check("and the other", [Input.is_action_pressed("test_ahead"), Input.get_joy_axis(0, JOY_AXIS_LEFT_Y)], [false, 0.0])

	finger(0, at.call(350, 50), true)
	finger(0, at.call(350, 50), false)
	await frames()
	check("a tap", got, [["area", Vector2(700, 100), 1]])
	got.clear()
	finger(0, at.call(350, 50), true)
	drag(0, at.call(360, 50))
	await frames()
	check("look", [view.take_look(), view.take_look()], [Vector2(20, 0), Vector2.ZERO])
	finger(1, at.call(320, 50), true)
	drag(1, at.call(310, 50))
	await frames()
	check("a pinch", got, [["area", 1.25]])
	finger(1, at.call(310, 50), false)
	finger(0, at.call(360, 50), false)
	view.touch_device = 2
	finger(0, at.call(200, 50), true)
	await frames()
	check("another device", [Input.is_joy_button_pressed(0, JOY_BUTTON_A), Input.is_joy_button_pressed(2, JOY_BUTTON_A)], [false, true])
	view.touch_device = -1
	await frames()
	check("none", Input.is_joy_button_pressed(2, JOY_BUTTON_A), false)
	finger(0, at.call(200, 50), false)
	await frames()

	# A real gamepad, though the game has it and the page isn't Godot's focus.
	var away := func() -> bool: return view.get_element_rect("away").size.x == 14.0
	view.release_focus()
	check("the controls show", away.call(), false)
	var pad := InputEventJoypadButton.new()
	pad.button_index = JOY_BUTTON_B
	pad.pressed = true
	Input.parse_input_event(pad)
	await frames(3)
	check("put away for a gamepad", away.call(), true)
	finger(0, at.call(50, 50), true)
	finger(0, at.call(50, 50), false)
	await frames(3)
	check("a finger brings them back", away.call(), false)
	view.queue_free()
	await frames()
