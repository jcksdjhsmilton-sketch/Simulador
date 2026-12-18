shader_type canvas_item;
// Molécula DENTRO da célula: maior que a de fora (para dar para ver o interior) e com contorno escuro.
varying vec4 cor;
void vertex() {
	cor = COLOR;
	VERTEX *= 1.7;
}
void fragment() {
	vec2 p = UV * 2.0 - 1.0;
	float d = length(p);
	float a = 1.0 - smoothstep(0.88, 1.0, d);
	float borda = smoothstep(0.62, 0.86, d);
	vec3 c = mix(cor.rgb * 1.05, cor.rgb * 0.45, borda);
	float hl = 1.0 - smoothstep(0.0, 0.28, length(p - vec2(-0.3, -0.3)));
	c += hl * 0.28;
	COLOR = vec4(c, a * cor.a);
}
