extends Node
## Checks how a page sits in a scene and what it leaves to the game: the size of one that nobody sized, the clicks that go to
## the controls behind it, and the keys that several pages hear as one. Quits with a pass or fail line and exit code. It runs
## with --headless.


const SCREEN := Vector2(1280, 720)
## A button at the top left, and nothing beside it.
const HUD := """<style>body { margin: 0 } button { position: absolute; left: 0; top: 0; width: 200px; height: 100px }</style>
	<button id=%s accesskey="%s">Go</button>"""

var checks := 0
var failures := 0
## The keys and buttons that came to the game itself.
var left := []


func _ready() -> void:
	# The window has no size with --headless, and Godot drops a mouse move outside it.
	get_window().size = Vector2i(SCREEN)
	await a_page_nobody_sized()
	await clicks_beside_what_it_shows()
	await a_click_beside_a_menu_closes_it()
	await several_pages_hear_their_keys_as_one()
	if failures == 0:
		print("RUIN TAKES SELFTEST PASSED: %d checks" % checks)
	else:
		print("RUIN TAKES SELFTEST FAILED: %d of %d checks" % [failures, checks])
	get_tree().quit(1 if failures else 0)


func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventKey and event.pressed:
		left.append(event.keycode)


func check(what: String, got: Variant, want: Variant) -> void:
	checks += 1
	if typeof(got) != typeof(want) or got != want:
		failures += 1
		print("FAILED: %s: got %s, want %s" % [what, var_to_str(got), var_to_str(want)])


func frames(count := 3) -> void:
	for i in count:
		await get_tree().process_frame


## A page with `html`, in `parent`, and what was activated on it.
func page(html: String, parent: Node = self) -> RuinView:
	var view := RuinView.new()
	view.gpu = false
	view.load_html(html)
	view.set_meta("heard", [])
	view.activated.connect(func(id: String) -> void: view.get_meta("heard").append(id))
	parent.add_child(view)
	return view


func heard(view: RuinView) -> Array:
	var was: Array = view.get_meta("heard").duplicate()
	view.get_meta("heard").clear()
	return was


func click(at: Vector2) -> void:
	var move := InputEventMouseMotion.new()
	move.position = at
	move.global_position = at
	get_viewport().push_input(move)
	for down: bool in [true, false]:
		var button := InputEventMouseButton.new()
		button.position = at
		button.global_position = at
		button.button_index = MOUSE_BUTTON_LEFT
		button.pressed = down
		get_viewport().push_input(button)


func press(key: Key) -> void:
	for down: bool in [true, false]:
		var event := InputEventKey.new()
		event.keycode = key
		event.physical_keycode = key
		event.unicode = String.chr(key).to_lower().unicode_at(0) if down else 0
		event.pressed = down
		get_viewport().push_input(event)


func a_page_nobody_sized() -> void:
	# As the editor's Add Node leaves a control: 40 by 40 pixels.
	for parent: Node in [Node2D.new(), Node3D.new(), Node.new(), CanvasLayer.new(), Control.new()]:
		add_child(parent)
		if parent is Control:
			parent.size = Vector2(500, 300)
		var size := Vector2(500, 300) if parent is Control else SCREEN
		for given: float in [0, 40]:
			var view := RuinView.new()
			view.gpu = false
			view.load_html("<p>Hello")
			view.size = Vector2(given, given)
			parent.add_child(view)
			await frames()
			check("%d by %d in a %s" % [given, given, parent.get_class()], view.size, size)
			if parent is Node2D:
				view.size = Vector2(300, 200)
				await frames()
				check("and what the game says since", view.size, Vector2(300, 200))
		parent.free()
	# What was given a size, or a place of its own, has it.
	for given: Rect2 in [Rect2(0, 0, 300, 41), Rect2(10, 20, 300, 200)]:
		var view := page("<p>Hello")
		view.position = given.position
		view.size = given.size
		await frames()
		check("one with a size", view.get_rect(), given)
		view.free()
	var box := HBoxContainer.new()
	add_child(box)
	var held := page("<p>Hello", box)
	held.custom_minimum_size = Vector2(40, 40)
	await frames()
	check("one in a container", held.size, Vector2(40, 40))
	box.free()


func clicks_beside_what_it_shows() -> void:
	var clicks := [0]
	var behind := Button.new()
	behind.size = SCREEN
	behind.pressed.connect(func() -> void: clicks[0] += 1)
	add_child(behind)
	var view := page(HUD % ["go", "m"])
	await frames()
	var on := Vector2(100, 50)
	var beside := Vector2(600, 400)
	var taken := func(at: Vector2) -> Array:
		clicks[0] = 0
		click(at)
		return [clicks[0], heard(view)]
	check("a click on its button", taken.call(on), [0, ["go"]])
	check("a click beside it", taken.call(beside), [1, []])
	view.takes_input = RuinView.TAKES_EVERYWHERE
	check("one beside it, on a page that's a window", taken.call(beside), [0, []])
	check("and on its button", taken.call(on), [0, ["go"]])
	view.takes_input = RuinView.TAKES_NOTHING
	check("a page that watches hears of it, and so does what's behind", taken.call(on), [1, ["go"]])
	view.takes_input = RuinView.TAKES_SHOWN
	check("and a page that did", taken.call(on), [0, ["go"]])
	check("beside it", taken.call(beside), [1, []])
	view.load_html("<body><style>body { background: #123 }</style>" + HUD % ["go", "m"] + "</body>")
	await frames()
	check("a page with a background is there all over", taken.call(beside), [0, []])
	view.visible = false
	check("a hidden one isn't", taken.call(on), [1, []])
	view.free()
	behind.free()


func a_click_beside_a_menu_closes_it() -> void:
	var view := page("""<style>#menu { inset: 0 auto auto 0; margin: 0; padding: 0; border: none; width: 200px; height: 100px }</style>
		<button id=open popovertarget=menu>Open</button><div id=menu popover>Menu</div>""")
	await frames()
	view.activate_element("open")
	await frames()
	check("it's open", view.get_element_rect("menu").size, Vector2(200, 100))
	click(Vector2(600, 400))
	await frames()
	check("and closed", view.get_element_rect("menu").size, Vector2.ZERO)
	view.free()


func several_pages_hear_their_keys_as_one() -> void:
	var views := [page(HUD % ["map", "m pad:select"]), page(HUD % ["bag", "i"]), page(HUD % ["quests", "q"] + "<input id=say accesskey=t>")]
	await frames()
	var pressed := func(key: Key) -> Array:
		left.clear()
		press(key)
		return views.map(heard) + [left.duplicate()]
	check("the first page's key", pressed.call(KEY_M), [["map"], [], [], []])
	check("the last one's", pressed.call(KEY_Q), [[], [], ["quests"], []])
	check("nobody's is the game's", pressed.call(KEY_X), [[], [], [], [KEY_X]])
	var pad := InputEventJoypadButton.new()
	pad.button_index = JOY_BUTTON_BACK
	pad.pressed = true
	get_viewport().push_input(pad)
	check("a gamepad's button", heard(views[0]), ["map"])
	views[1].grab_focus()
	check("with Godot's focus on another", pressed.call(KEY_M), [["map"], [], [], []])
	pressed.call(KEY_T)
	check("the key of a field is not typed in it", [views[2].has_focus(), views[2].get_element_value("say")], [true, ""])
	check("and it's typed in then", pressed.call(KEY_M), [[], [], [], []])
	check("what's typed", views[2].get_element_value("say"), "m")
	views[2].release_focus()

	var window := page("<button id=close accesskey=c>Close</button>")
	window.takes_input = RuinView.TAKES_EVERYWHERE
	await frames()
	check("a window keeps them from the pages behind it, not from the game", pressed.call(KEY_M), [[], [], [], [KEY_M]])
	pressed.call(KEY_C)
	check("and has its own", heard(window), ["close"])
	window.free()
	views[0].visible = false
	check("a hidden page hears nothing", pressed.call(KEY_M), [[], [], [], [KEY_M]])
	for view: RuinView in views:
		view.free()
