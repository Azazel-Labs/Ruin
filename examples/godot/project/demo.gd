extends RuinView
## The game's side of the demo page: Ruin reports the buttons pressed by id, and the game writes back.

var presses := 0


func _on_activated(id: String) -> void:
	match id:
		"press":
			presses += 1
			set_element_text("count", "Pressed %d %s" % [presses, "time" if presses == 1 else "times"])
		"spin":
			var cube := get_node("../../Scene/Cube")
			cube.spinning = not cube.spinning
			set_element_class("spin", "on", cube.spinning)


func _on_value_changed(id: String, value: Variant) -> void:
	if id == "name":
		set_element_text("count", "Hello, %s" % value)
