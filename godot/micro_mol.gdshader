shader_type canvas_item;
// Molécula: esfera pequena e brilhante. A cor vem da instância (cor da molécula).
varying vec4 cor;
void vertex() {
	cor = COLOR;
}
void fragment() {
	vec2 p = UV * 2.0 - 1.0;
	float d = length(p);
	float a = 1.0 - smoothstep(0.82, 1.0, d);
	vec3 n = vec3(p, sqrt(max(1.0 - d * d, 0.0)));
	vec3 L = normalize(vec3(-0.45, -0.55, 0.7));
	float dif = 0.62 + 0.38 * max(dot(n, L), 0.0);
	float esp = pow(max(dot(reflect(-L, n), vec3(0.0, 0.0, 1.0)), 0.0), 24.0);
	float borda = pow(d, 3.0) * 0.18;
	vec3 c = cor.rgb * dif * (1.0 - borda) + vec3(esp * 0.55);
	COLOR = vec4(c, a * cor.a);
}
