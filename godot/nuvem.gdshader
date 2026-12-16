shader_type spatial;
render_mode unshaded, cull_back, depth_draw_never;
uniform sampler2D ruido : filter_linear_mipmap, repeat_enable;
uniform float cobertura = 0.0;
uniform float brilho = 0.35;
uniform float fade = 1.0;
varying vec3 p;
void vertex() {
	p = VERTEX;
}
void fragment() {
	vec2 uv = p.xy + p.z * vec2(0.71, 0.53);
	float n1 = texture(ruido, uv * 0.012 + vec2(TIME * 0.003, TIME * 0.0015)).r;
	float n2 = texture(ruido, uv * 0.03 - vec2(TIME * 0.004, 0.0)).r;
	float dens = n1 * 0.7 + n2 * 0.3;
	float a = smoothstep(1.0 - cobertura, 1.0 - cobertura + 0.18, dens) * fade;
	vec3 cc = mix(vec3(0.65, 0.68, 0.75), vec3(1.0), brilho);
	ALBEDO = pow(cc, vec3(2.2));
	ALPHA = a * 0.85;
}
