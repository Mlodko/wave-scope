extends SubViewportContainer

@onready var view = $SubViewport
@onready var fader = $SubViewport/ColorRect

func _ready():
	# Connect to the window resize signal
	get_tree().root.size_changed.connect(_on_window_resized)
	_on_window_resized()

func _on_window_resized():
	var new_size = get_tree().root.size
	print("Changing size to (%f, %f)" % [new_size.x, new_size.y])
	
	# 1. Force the Viewport to the actual window resolution
	view.size = new_size
	print("New view size: (%f, %f)" % [view.size.x, view.size.y])
	
	# 2. Force the ColorRect to match
	fader.size = new_size
	print("New fader size: (%f, %f)" % [fader.size.x, fader.size.y])
	
	# 3. Tell the Viewport to clear the 'stretched' junk once
	view.render_target_clear_mode = SubViewport.CLEAR_MODE_ONCE
