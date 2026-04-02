extends SubViewport

@onready var fader = $ColorRect

func _ready():
	render_target_clear_mode = SubViewport.CLEAR_MODE_NEVER
	# Connect to the size_changed signal
	size_changed.connect(_on_size_changed)

func _on_size_changed():
	# 1. Manually match the fader to the new high-res size
	if fader:
		fader.size = size
		fader.queue_redraw()
	
	# 2. THE SECRET SAUCE:
	# Briefly allow the viewport to clear itself once so 
	# we don't get 'stretched' artifacts from the old resolution.
	render_target_clear_mode = SubViewport.CLEAR_MODE_ONCE
