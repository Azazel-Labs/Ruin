extends Node
## Plays the demo by itself, for a film of it: an autoload, added by `install.py --film`. It presses the demo's own
## actions and turns the camera as the mouse would. Godot's Movie Maker (`--write-movie`) saves the frames.

## On the wide floor by the first robot.
const START := Vector3(60.6, -5.8, 57.3)
const SECONDS := 16.0

var time := 0.0
var player: Player


func _ready() -> void:
	seed(7)
	# After the demo's own menu is up, straight to the level.
	await get_tree().create_timer(0.5).timeout
	# The demo opens full screen, and the movie would be cut to its own shape.
	Settings.config_file.set_value("video", "display_mode", Window.MODE_WINDOWED)
	get_window().mode = Window.MODE_WINDOWED
	get_window().size = get_window().content_scale_size
	get_node(^"/root/main").replace_main_scene(load("res://level/level.tscn"))


func _process(delta: float) -> void:
	player = get_node_or_null(^"/root/main/Level/SpawnedNodes/1")
	if not player:
		return
	Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	if time == 0.0:
		player.global_position = START
		print("The film starts at frame %d" % Engine.get_process_frames())
	time += delta
	var foe := _nearest()
	if foe:
		_turn_to(foe.global_position + Vector3.UP * 1.4, delta)
	_hold(&"move_forward", time > 0.6 and time < 1.6)
	_hold(&"aim", time > 2.2)
	_hold(&"shoot", time > 3.2 and foe != null)
	_hold(&"move_left", time > 4.0 and fmod(time, 4.0) < 1.4)
	_hold(&"move_right", time > 4.0 and fmod(time, 4.0) > 2.2)
	if time > SECONDS:
		get_tree().quit()


func _hold(action: StringName, on: bool) -> void:
	if on != Input.is_action_pressed(action):
		if on:
			Input.action_press(action)
		else:
			Input.action_release(action)


func _nearest() -> Node3D:
	var best: Node3D = null
	for node in player.get_parent().get_children():
		if node.has_signal(&"exploded") and not node.dead:
			if not best or _far(node) < _far(best):
				best = node
	return best


func _far(node: Node3D) -> float:
	return node.global_position.distance_to(player.global_position)


## Turns the camera towards a place, no faster than a hand would.
func _turn_to(place: Vector3, delta: float) -> void:
	var input := player.player_input
	var camera := input.camera_camera
	var to := camera.global_transform.affine_inverse() * place
	var turn := Vector2(atan2(to.x, -to.z), -atan2(to.y, Vector2(to.x, to.z).length()))
	# It starts out looking there.
	input.rotate_camera(turn if time < 0.4 else (turn * 5.0 * delta).limit_length(2.0 * delta))
