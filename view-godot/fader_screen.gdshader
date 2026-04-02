shader_type canvas_item;

uniform sampler2D screen_tex : hint_screen_texture;
uniform float fade_speed : hint_range(0.0, 1.0) = 0.6;
uniform float background_threshold : hint_range(0.0, 1.0) = 0.1;

void fragment() {
    // Sample the previous frame
    vec4 prev = textureLod(screen_tex, SCREEN_UV, 0.0);
    
	if (prev.r <= background_threshold && prev.g <= background_threshold && prev.b <= background_threshold) {
		COLOR = prev;
	} else {
	    // 1. Force the Alpha to 1.0 so we're only working with brightness
	    // 2. Multiply the RGB values to dim them
	    vec3 faded_color = prev.rgb * (1.0 - fade_speed);
		float faded_a = prev.a * (1.0 - fade_speed);
	    // 3. Output as fully opaque (to ensure it overwrites the 'Never Clear' buffer)
	    COLOR = vec4(faded_color, faded_a);
	}
}