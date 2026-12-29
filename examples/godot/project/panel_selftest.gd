extends Node
## Looks at pages in the world as cameras see them, and uses them there with the mouse and with a ray, then quits with a pass or
## fail line and exit code. It opens a window, as Godot draws nothing with --headless. With `-- --ruin-save` each picture goes to
## user://ruin-selftest.

## The view's size: 4 pixels for each of the page's.
const SIZE := 256
const SCENE := Color8(51, 102, 204)
const RED := Color8(255, 0, 0)
const GREEN := Color8(0, 255, 0)
const BLUE := Color8(0, 0, 255)
const YELLOW := Color8(255, 255, 0)
const MAGENTA := Color8(255, 0, 255)
const ORANGE := Color8(255, 128, 0)
## Far from the world's middle, where a matrix that has the camera's place in it would lose its digits.
const MIDDLE := Vector3(5000, 3, -4000)
const PAGE := """<style>
	body { margin: 0; height: 100vh; perspective: 500px }
	main { position: absolute; inset: 0; transform-style: preserve-3d }
	main > * { position: absolute; width: 20px; height: 20px; padding: 0; border: 0; border-radius: 0 }
	#a { left: 0; top: 0; background: rgb(255, 0, 0) }
	#b { right: 0; top: 0; background: rgb(0, 255, 0) }
	#c { left: 0; bottom: 0; background: rgb(0, 0, 255) }
	#glass { right: 0; bottom: 0; backdrop-filter: invert(1) }
	#up { left: 22px; top: 22px; background: rgb(255, 255, 0); transform: translateZ(32px) }
	#fin { right: 0; top: 22px; background: rgb(255, 128, 0); clip-path: path("M 0 0 H 20 V 20 Q 0 20 0 0 Z") }
	#go { left: 22px; bottom: 0; background: rgb(255, 0, 255) }
	#go:hover { background: rgb(0, 255, 255) }
	</style><body><main><div id="a"></div><div id="b"></div><div id="c"></div><div id="glass"></div><div id="up"></div><div id="fin"></div>
	<button id="go"></button></main></body>"""

var checks := 0
var failures := 0
var played := false
var heard := []
var viewport := SubViewport.new()
var camera := Camera3D.new()
var panel := RuinPanel3D.new()
var view := RuinView.new()


func _ready() -> void:
	make()
	await play()
	# A script error stops it halfway, with no check that fails.
	check("it played to its end", played)
	if failures == 0:
		print("RUIN PANEL SELFTEST PASSED: %d checks" % checks)
	else:
		print("RUIN PANEL SELFTEST FAILED: %d of %d checks" % [failures, checks])
	get_tree().quit(1 if failures else 0)


## A page that fills the view of a camera 2 away from it.
func make() -> void:
	viewport.size = Vector2i(SIZE, SIZE)
	viewport.own_world_3d = true
	viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(viewport)
	var world := WorldEnvironment.new()
	world.environment = Environment.new()
	world.environment.background_mode = Environment.BG_COLOR
	world.environment.background_color = SCENE
	viewport.add_child(world)
	camera.fov = rad_to_deg(2 * atan(0.25))
	camera.position = MIDDLE + Vector3(0, 0, 2)
	viewport.add_child(camera)
	panel.page_size = Vector2(64, 64)
	panel.width = 1
	panel.resolution = 4
	panel.pointer_color = Color.WHITE
	panel.position = MIDDLE
	view.load_html(PAGE)
	view.activated.connect(func(id): heard.append(id))
	panel.add_child(view)
	viewport.add_child(panel)


func check(what: String, ok: bool) -> void:
	checks += 1
	if not ok:
		failures += 1
	print("ruin panel selftest: %s: %s" % [what, "yes" if ok else "NO"])


## Whether the view has each color at its point of the page's pixels within a time: what draws a panel is compiled first.
func shows(what: String, points: Array, seconds := 5.0) -> void:
	var seen: Image
	var got := []
	var until := Time.get_ticks_msec() + seconds * 1000
	while true:
		await RenderingServer.frame_post_draw
		seen = viewport.get_texture().get_image()
		got = points.map(func(p): return seen.get_pixelv(Vector2i(p[0] * SIZE / 64.0)))
		var same := range(points.size()).all(func(i): return close(got[i], points[i][1]))
		if same or Time.get_ticks_msec() > until:
			break
	var ok := range(points.size()).all(func(i): return close(got[i], points[i][1]))
	check(what, ok)
	if not ok:
		for i in points.size():
			if not close(got[i], points[i][1]):
				print("ruin panel selftest:   at %s it's %s, not %s" % [points[i][0], got[i], points[i][1]])
	if not ok or "--ruin-save" in OS.get_cmdline_user_args():
		DirAccess.make_dir_recursive_absolute("user://ruin-selftest")
		seen.save_png("user://ruin-selftest/panel-%s.png" % what.replace(" ", "-").replace(",", ""))


func close(a: Color, b: Color) -> bool:
	return maxf(maxf(absf(a.r - b.r), absf(a.g - b.g)), absf(a.b - b.b)) < 5.0 / 255


func look_from(away: Vector3) -> void:
	camera.position = MIDDLE + away
	camera.look_at(MIDDLE)


func mouse(at: Vector2, button := false, down := false) -> void:
	var event: InputEventMouse
	if button:
		event = InputEventMouseButton.new()
		event.button_index = MOUSE_BUTTON_LEFT
		event.pressed = down
	else:
		event = InputEventMouseMotion.new()
	event.button_mask = MOUSE_BUTTON_MASK_LEFT if down else 0
	event.position = at * SIZE / 64.0
	viewport.push_input(event)


## Where the yellow box has point `at` of the page: 32 of its pixels straight off it, half as far as the page is wide.
func raised(at: Vector2) -> Vector3:
	var across := panel.get_point_position(at + Vector2(4, 0)) - panel.get_point_position(at - Vector2(4, 0))
	var down := panel.get_point_position(at + Vector2(0, 4)) - panel.get_point_position(at - Vector2(0, 4))
	return panel.get_point_position(at) + down.cross(across).normalized() * 0.5


func play() -> void:
	var inverted := Color(1 - SCENE.r, 1 - SCENE.g, 1 - SCENE.b)
	var front := [
		[Vector2(5, 5), RED], [Vector2(58, 5), GREEN], [Vector2(5, 58), BLUE], [Vector2(58, 58), inverted],
		[Vector2(32, 5), SCENE], [Vector2(32, 32), YELLOW], [Vector2(32, 60), MAGENTA],
		# 32 pixels off the page is a quarter of the way to the camera, so 10 pixels from the middle are 13.
		[Vector2(20, 32), YELLOW], [Vector2(17, 32), SCENE],
		# In a clip path with a curved side.
		[Vector2(58, 26), ORANGE], [Vector2(47, 40), SCENE],
	]
	await shows("a page stands in the world", front, 300)
	look_from(Vector3(0, 0, -2))
	await shows("from behind there is nothing", [[Vector2(58, 5), SCENE], [Vector2(5, 5), SCENE]])
	panel.behind = 1
	await shows("unless it shows there, mirrored", [[Vector2(58, 5), RED], [Vector2(5, 5), GREEN]])
	look_from(Vector3(0, 0, 2))
	for samples in [Viewport.MSAA_4X, Viewport.MSAA_DISABLED]:
		viewport.msaa_3d = samples
		await shows("with %d samples a pixel" % (4 if samples else 1), front, 60)

	var card := MeshInstance3D.new()
	card.mesh = QuadMesh.new()
	card.mesh.size = Vector2(0.3, 0.3)
	card.material_override = StandardMaterial3D.new()
	card.material_override.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	card.position = MIDDLE + Vector3(-0.4, 0.4, 0.1)
	viewport.add_child(card)
	await shows("what is in front hides it", [[Vector2(5, 5), Color.WHITE], [Vector2(58, 5), GREEN]])
	card.position.z -= 0.3
	await shows("what is behind does not", [[Vector2(5, 5), RED], [Vector2(58, 5), GREEN]])
	card.free()
	panel.visible = false
	await shows("a hidden one does not show", [[Vector2(5, 5), SCENE]])
	panel.visible = true

	for bent in [[60.0, 0], [-60.0, 0], [60.0, 1], [-60.0, 1], [60.0, 2], [-60.0, 2]]:
		var curve: float = bent[0]
		panel.curve = curve
		panel.bend = bent[1]
		var how := "%d %s" % [curve, ["side to side", "top to bottom", "as a dome"][bent[1]]]
		var points := []
		# Clear of the yellow box, which is raised by half the page's width: bent away, it covers from 12 to 52 of the view.
		for p in [[Vector2(6, 6), RED], [Vector2(58, 6), GREEN], [Vector2(6, 58), BLUE], [Vector2(26, 60), MAGENTA]]:
			var there := panel.get_point_position(p[0])
			var from := camera.position
			var found = panel.get_point_at(from, there - from)
			check("a ray finds the page, bent %s" % how, found != null and found.distance_to(p[0]) < 0.1)
			points.append([camera.unproject_position(there) * 64.0 / SIZE, p[1]])
		await shows("a page bent %s is where its points are" % how, points)
		points = [Vector2(24, 32), Vector2(40, 32), Vector2(32, 24), Vector2(32, 40)].map(
			func(at): return [camera.unproject_position(raised(at)) * 64.0 / SIZE, YELLOW])
		await shows("and what stands off it, bent %s" % how, points)
		check("not from behind", panel.get_point_at(MIDDLE - Vector3(0, 0, 2), Vector3(0, 0, 1)) == null)
	panel.curve = 0
	panel.bend = 0

	var button := Vector2(32, 54)
	mouse(button)
	await shows("the mouse is over a button", [[Vector2(32, 60), Color8(0, 255, 255)]])
	mouse(button, true, true)
	mouse(button, true, false)
	check("a click presses it", heard == ["go"])
	heard.clear()
	mouse(Vector2(32, 5))
	await shows("and leaves it", [[Vector2(32, 60), MAGENTA]])
	mouse(Vector2(32, 5), true, true)
	mouse(Vector2(32, 5), true, false)
	check("a click beside it doesn't", heard.is_empty())
	# It moves under the mouse, which is still.
	panel.position = MIDDLE + Vector3(0, 0.75, 0)
	await shows("a button comes under the mouse", [[Vector2(32, 5), Color8(0, 255, 255)]])
	panel.position = MIDDLE
	await shows("and goes", [[Vector2(32, 60), MAGENTA]])

	var aim := panel.get_point_position(button) - camera.position
	check("a ray points at it", panel.point_at(camera.position, aim))
	check("and presses it", panel.press())
	await shows("its mark is there", [[Vector2(26, 60), Color8(0, 255, 255)], [button, Color.WHITE]])
	panel.release()
	check("which the game hears", heard == ["go"])
	check("one that misses doesn't", not panel.point_at(camera.position, Vector3.UP))
	await shows("the mark is gone", [[button, MAGENTA]])
	panel.free()
	await shows("and so is the page, once it's freed", [[Vector2(5, 5), SCENE]])
	played = true
