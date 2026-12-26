extends CanvasLayer
## A Ruin page as the HUD of Godot's Third Person Shooter demo. An autoload: it finds the player and the robots in
## the level once there is one, and changes none of the demo's own scripts.

const RADAR_RANGE := 45.0
const RADAR_RADIUS := 78.0
const FOES := 4
const HEAD := Vector3.UP * 3.0

var page := RuinView.new()
var player: Player
## The robots with a tag, by its number, and the health each had last frame.
var foes: Array[Node3D] = [null, null, null, null]
var health: Array[int] = [0, 0, 0, 0]
var destroyed := 0
var shots := 0
var hits := 0
## What was left of the rifle's cooldown last frame. All of it at first: the timer runs once as the player spawns.
var cooling := INF


func _ready() -> void:
	page.page = "res://ruin/hud.html"
	page.set_anchors_preset(Control.PRESET_FULL_RECT)
	page.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(page)


func _process(_delta: float) -> void:
	var spawned := get_node_or_null(^"/root/main/Level/SpawnedNodes")
	var spawn: Player = spawned.get_node_or_null(^"1") if spawned else null
	if spawn and spawn != player:
		# The demo's frame rate is in the page's corner. Its key still shows it.
		get_node(^"/root/main/Level/Debug").hide()
	player = spawn
	page.visible = player != null and page.is_page_loaded()
	if not page.visible:
		return
	player.crosshair.modulate.a = 0.0
	# The page is made for a screen 720 pixels high.
	page.zoom = page.size.y / 720.0
	_watch(spawned)
	_gun()
	var camera := player.player_input.camera_camera
	var locked := false
	for i in FOES:
		locked = _foe(i, camera) or locked
	page.set_element_class("alarm", "on", locked)
	var heading := camera.global_rotation.y
	page.set_element_style("turn", "transform", "rotate(%.1fdeg)" % rad_to_deg(heading))


## Gives each new robot a tag of its own.
func _watch(spawned: Node) -> void:
	for node in spawned.get_children():
		if node.has_signal(&"exploded") and not node.dead and node not in foes:
			var free := foes.find(null)
			if free >= 0:
				foes[free] = node
				health[free] = node.health


## A robot's tag, its dot on the radar, and what hitting it does. Returns whether it's about to fire.
func _foe(i: int, camera: Camera3D) -> bool:
	var tag := "foe-%d" % i
	var blip := "blip-%d" % i
	var foe = foes[i]
	if is_instance_valid(foe) and foe.health < health[i]:
		hits += health[i] - foe.health
		health[i] = foe.health
		page.set_element_text("hits", str(hits))
		_restart("hit", hits)
		if foe.dead:
			destroyed += 1
			page.set_element_text("count", "%d / %d" % [mini(destroyed, FOES), FOES])
			page.set_element_class("pip-%d" % mini(destroyed - 1, FOES - 1), "done", true)
			_restart("kill", destroyed)
	if not is_instance_valid(foe) or foe.dead:
		foes[i] = null
		page.set_element_class(tag, "on", false)
		page.set_element_class(blip, "on", false)
		return false

	var away: Vector3 = foe.global_position - player.global_position
	var seen: Vector3 = foe.global_position + HEAD
	var near := away.length() < RADAR_RANGE
	var shown := near and not camera.is_position_behind(seen) and _in_sight(camera, seen, foe)
	page.set_element_class(tag, "on", shown)
	if shown:
		var at := camera.unproject_position(seen) / page.zoom
		page.set_element_style(tag, "transform", "translate(%.1fpx, %.1fpx)" % [at.x, at.y])
		page.set_element_text("far-%d" % i, "%d m" % roundi(away.length()))
		page.set_element_attribute(tag, "data-health", str(foe.health))
	var aims: bool = foe.state >= foe.State.AIM
	page.set_element_class(tag, "aims", aims)
	page.set_element_class(blip, "on", near)
	var on_radar := Vector2(away.x, away.z).rotated(camera.global_rotation.y) / RADAR_RANGE * RADAR_RADIUS
	page.set_element_style(blip, "transform", "translate(%.1fpx, %.1fpx)" % [on_radar.x, on_radar.y])
	return aims


func _in_sight(camera: Camera3D, at: Vector3, foe: Node3D) -> bool:
	var ray := PhysicsRayQueryParameters3D.create(camera.global_position, at, 0b11, [player.get_rid(), foe.get_rid()])
	return camera.get_world_3d().direct_space_state.intersect_ray(ray).is_empty()


func _gun() -> void:
	var left := player.fire_cooldown.time_left
	# The demo's rifle starts this timer again as it fires.
	if left > cooling:
		shots += 1
		page.set_element_text("shots", str(shots))
	cooling = left
	if shots > 0:
		page.set_element_text("accuracy", "%d%%" % mini(100, roundi(100.0 * hits / shots)))
	var charge := 100.0 * (1.0 - left / player.fire_cooldown.wait_time)
	page.set_element_style("charge", "width", "%.0f%%" % charge)
	page.set_element_class("reticle", "aim", player.player_input.aiming)
	page.set_element_text("mode", "Aiming" if player.player_input.aiming else "Hip")


## Plays an animation again: two elements have it, and take turns.
func _restart(id: String, turn: int) -> void:
	page.set_element_class("%s-%d" % [id, (turn + 1) % 2], "go", false)
	page.set_element_class("%s-%d" % [id, turn % 2], "go", true)
