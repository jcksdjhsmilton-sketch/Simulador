shader_type canvas_item;
// Água do mundo microscópico (2D): tons de verde-azulado com linhas de corrente que derivam devagar.
uniform sampler2D ondas : filter_linear_mipmap, repeat_enable;
uniform sampler2D fino : filter_linear_mipmap, repeat_enable;
uniform vec2 cam = vec2(1200.0, 750.0);
uniform vec2 tela = vec2(1280.0, 720.0);
uniform float esc = 1.3;
void fragment() {
	vec2 w = cam + (UV - 0.5) * tela / esc;
	vec2 fl = vec2(TIME * 3.0, TIME * 2.0);
	float a = texture(ondas, (w + fl) * 0.0016).r;
	float b = texture(fino, (w - fl * 1.4) * 0.0035).r;
	float prof = texture(ondas, w * 0.0006 + vec2(0.31, 0.17)).r;
	vec3 c = mix(vec3(0.38, 0.74, 0.72), vec3(0.22, 0.58, 0.68), a);
	c = mix(c, vec3(0.52, 0.80, 0.60), smoothstep(0.55, 0.85, prof) * 0.5);
	c = mix(c, vec3(0.18, 0.46, 0.60), smoothstep(0.38, 0.1, prof) * 0.4);
	c += (1.0 - smoothstep(0.0, 0.025, abs(a - 0.5))) * 0.20;
	c += (1.0 - smoothstep(0.0, 0.02, abs(b - 0.45))) * 0.14;
	float brilho = texture(fino, (w + fl * 0.6) * 0.0009 + vec2(0.5, 0.2)).r;
	c += smoothstep(0.62, 0.9, brilho) * 0.07;
	COLOR = vec4(c, 1.0);
}
