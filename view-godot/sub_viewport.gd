extends SubViewport

func _ready():
	# 1. Start with Always to clear the junk
	render_target_clear_mode = SubViewport.CLEAR_MODE_ALWAYS
	
	# 2. Wait two frames for the GPU to initialize the buffer
	await get_tree().process_frame
	await get_tree().process_frame
	
	# 3. Switch to Never
	render_target_clear_mode = SubViewport.CLEAR_MODE_NEVER
