extends Node3D
## A page that stands in the world: its buttons and sliders light a glasshouse and turn its plants. Drag anywhere else to walk
## around it.

## Each time of day: the sky, the light that comes from it, and what the page says.
const TIMES := {
	"dawn": [Color(0.16, 0.1, 0.16), Color(1, 0.62, 0.5), "Dew on the glass"],
	"noon": [Color(0.2, 0.32, 0.36), Color(1, 0.96, 0.86), "Vents open"],
	"dusk": [Color(0.03, 0.075, 0.09), Color(0.25, 0.4, 0.55), "Ferns, mostly"],
}

@onready var view: RuinView = $Panel/View
@onready var plants: Node3D = $Plants

var turning := 0.2


func _ready() -> void:
	plant()
	view.activated.connect(_on_activated)
	view.value_changed.connect(_on_value_changed)


func _process(delta: float) -> void:
	plants.rotate_y(turning * delta)


## The mouse is the panel's while it's on it, and the rest comes here.
func _unhandled_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion and event.button_mask & MOUSE_BUTTON_MASK_LEFT:
		$Around.rotate_y(-event.relative.x * 0.004)


func _on_activated(id: String) -> void:
	if not TIMES.has(id):
		return
	for time in TIMES:
		view.set_element_class(time, "on", time == id)
	$World.environment.background_color = TIMES[id][0]
	$Sun.light_color = TIMES[id][1]
	view.set_element_text("says", TIMES[id][2])


func _on_value_changed(id: String, value: Variant) -> void:
	view.set_element_text(id + "-shows", str(roundi(float(value))))
	if id == "lamp":
		$Lamp.light_energy = float(value) / 12
	elif id == "turn":
		turning = float(value) / 100


## A ring of ferns, each a few leaves that lean out.
func plant() -> void:
	var leaf := PrismMesh.new()
	leaf.size = Vector3(0.09, 0.62, 0.015)
	var green := StandardMaterial3D.new()
	green.albedo_color = Color(0.13, 0.42, 0.2)
	green.roughness = 0.6
	leaf.material = green
	for i in 9:
		var fern := Node3D.new()
		var angle := TAU * i / 9
		fern.position = Vector3(cos(angle) * 1.5, 0, sin(angle) * 1.5)
		plants.add_child(fern)
		for j in 11:
			var one := MeshInstance3D.new()
			one.mesh = leaf
			var lean := Basis(Vector3.UP, TAU * j / 11 + i) * Basis(Vector3.RIGHT, 0.35 + 0.5 * (j % 3) / 2.0)
			one.transform = Transform3D(lean, lean * Vector3(0, 0.33, 0))
			fern.add_child(one)
