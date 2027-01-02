extends RuinView
## Your first page: first_page.html, beside this script. It shows these variables and calls these functions, by their names.

var gold := 40
var bag: Array[String] = []


func buy() -> void:
	gold -= 12
	bag.append("Lamp")
