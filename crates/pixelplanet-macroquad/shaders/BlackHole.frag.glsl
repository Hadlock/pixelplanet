#version 130
precision mediump float;

varying lowp vec2 uv;

uniform float pixels;

uniform vec4 colors[3];

uniform float radius;
uniform float light_width;

void main() {
	// pixelize uv
	vec2 uv = floor(uv*pixels)/pixels;
	
	// distance from center
	float d_to_center = distance(uv, vec2(0.5));
	
	vec4 col = colors[0];	
	if (d_to_center > radius - light_width) {
		col = colors[1];
	}	
	if (d_to_center > radius - light_width * 0.5) {
		col = colors[2];
	}
	
	float a = step(d_to_center, radius);
	gl_FragColor = vec4(col.rgb, a * col.a);
}
