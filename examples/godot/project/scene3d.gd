extends RuinView
## A 3D scene in a page: the moons go round, the camera follows the mouse, and a click says what's under it.

const ABOUT := {
	"Tessaly": "Click a moon.",
	"Lumen": "The inner moon: ice, and a day of nine hours.",
	"Ferrum": "The outer moon: iron, with a station over it.",
}

var time := 0.0
var turn := 0.0


func _ready() -> void:
	page_loaded.connect(_on_page_loaded)
	scene_clicked.connect(_on_scene_clicked)


func _on_page_loaded() -> void:
	set_element_scene("system", FileAccess.get_file_as_string("res://pages/system.scene"))


func _process(delta: float) -> void:
	time += delta
	set_scene_transform("system", "inner", Transform3D(Basis(Vector3.UP, time * 0.5), Vector3.ZERO))
	set_scene_transform("system", "outer", Transform3D(Basis(Vector3.UP, 2.4 + time * 0.2), Vector3.ZERO))
	var toward := (get_local_mouse_position().x / size.x - 0.5) * 1.2
	turn = lerpf(turn, toward, minf(1.0, delta * 4.0))
	set_element_camera("system", Vector3(0, 7, 13).rotated(Vector3.UP, turn), Vector3.ZERO, 38)


func _on_scene_clicked(_id: String, node: String) -> void:
	if ABOUT.has(node):
		set_element_text("name", node)
		set_element_text("about", ABOUT[node])
