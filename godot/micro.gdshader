shader_type canvas_item;
// Agua do mundo microscopico (2D): degrade suave verde-azulado com poucas linhas de corrente.
// De longe as linhas finas somem para nao virar chuvisco.
uniform sampler2D ondas : filter_linear_mipmap, repeat_enable;
uniform sampler2D fino : filter_linear_mipmap, repeat_enable;
uniform vec2 cam = vec2(1200.0, 750.0);
uniform vec2 tela = vec2(1280.0, 720.0);
uniform float esc = 3.0;
void fragment() {
	vec2 w = cam + (UV - 0.5) * tela / esc;
	vec2 fl = vec2(TIME * 3.0, TIME * 2.0);
	float a = texture(ondas, (w + fl) * 0.0009).r;
	float b = texture(fino, (w - fl * 1.4) * 0.0012).r;
	float prof = texture(ondas, w * 0.0004 + vec2(0.31, 0.17)).r;
	vec3 c = mix(vec3(0.40, 0.73, 0.73), vec3(0.27, 0.62, 0.70), smoothstep(0.2, 0.8, a));
	c = mix(c, vec3(0.54, 0.80, 0.66), smoothstep(0.50, 0.90, prof) * 0.55);
	c = mix(c, vec3(0.22, 0.50, 0.64), (1.0 - smoothstep(0.10, 0.45, prof)) * 0.45);
	float perto = smoothstep(0.8, 2.5, esc);
	c += (1.0 - smoothstep(0.0, 0.018, abs(a - 0.5))) * 0.11 * (0.35 + 0.65 * perto);
	c += (1.0 - smoothstep(0.0, 0.014, abs(b - 0.45))) * 0.07 * perto;
	COLOR = vec4(c, 1.0);
}
