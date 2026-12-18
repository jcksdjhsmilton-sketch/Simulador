shader_type canvas_item;
// Molécula livre na água: disco plano com um brilho pequeno. A cor vem da instância.
varying vec4 cor;
void vertex() {
	cor = COLOR;
}
void fragment() {
	vec2 p = UV * 2.0 - 1.0;
	float d = length(p);
	float a = 1.0 - smoothstep(0.85, 1.0, d);
	float rim = smoothstep(0.55, 0.95, d);
	vec3 c = mix(cor.rgb * 1.05, cor.rgb * 0.70, rim);
	float hl = 1.0 - smoothstep(0.0, 0.30, length(p - vec2(-0.35, -0.35)));
	c += hl * 0.30;
	COLOR = vec4(c, a * cor.a);
}
