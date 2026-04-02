extends Node2D

@export var line_color: Color = Color.GREEN
@export var thickness: float = 1.5
@export var scale_factor: float = 2.0
@export var max_gap_factor: float = 0.1

# This is our single point of truth
var current_points: PackedVector2Array = []

func _process(_delta):
	queue_redraw()

func _draw():
	if current_points.size() < 2:
		return
	
	var viewport_size = get_viewport_rect().size;
	var center = viewport_size / 2.0
	
	var dynamic_scale = viewport_size / 2.0 * 0.8 * scale_factor
	
	var max_distance = sqrt(viewport_size.x**2 + viewport_size.y**2) * max_gap_factor
	
	# Draw segments with internal alpha decay (the "Comet" look)
	for i in range(1, current_points.size()):
		var p1: Vector2 = (current_points[i-1] * dynamic_scale.x) + center
		var p2: Vector2 = (current_points[i] * dynamic_scale.y) + center
		
		if p2.distance_to(p1) >= max_distance:
			continue
		if i % 1000 == 0:
			print("Drawing line from (%f, %f) to (%f, %f)" % [p1.x, p1.y, p2.x, p2.y])
		
		var alpha = float(i) / current_points.size()
		var col = line_color
		col.a = alpha
		
		
		draw_line(p1, p2, col, thickness)
