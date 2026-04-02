extends Node

@onready var drawer_node = %Drawer;
@export var buffer_size: int = 500;

var bus_index: int;
var capture_effect: AudioEffectCapture;

# Called when the node enters the scene tree for the first time.
func _ready() -> void:
	get_window().min_size = Vector2i(512,512)
	bus_index = AudioServer.get_bus_index("Oscilloscope");
	capture_effect = AudioServer.get_bus_effect(bus_index, 0);

# Called every frame. 'delta' is the elapsed time since the previous frame.
func _process(_delta: float) -> void:
	if not capture_effect or not drawer_node:
		return;
		
	var frames = capture_effect.get_buffer(min(capture_effect.get_frames_available(), buffer_size))
	
	if frames.size() > 0:
		drawer_node.current_points = frames;
