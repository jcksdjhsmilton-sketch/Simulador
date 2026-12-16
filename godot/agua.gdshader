shader_type spatial;
render_mode unshaded, cull_disabled;
uniform sampler2D ondas : filter_linear_mipmap, repeat_enable;
uniform sampler2D fino : filter_linear_mipmap, repeat_enable;
uniform sampler2D pontos : filter_linear_mipmap, repeat_enable;
uniform float atm = 1.0;
uniform float nivel = -1.0;
uniform float temp = 15.0;
uniform float micro = 0.0;
varying vec3 p;
void vertex() {
	vec3 d = normalize(VERTEX);
	VERTEX = d * (100.0 + nivel * 5.0);
	p = VERTEX;
}
void fragment() {
	float d = nivel - UV.x;
	float gelo = 1.0 - step(-2.0, temp - 50.0 * (p.y * p.y) / dot(p, p));
	vec2 uv = p.xy + p.z * vec2(0.71, 0.53);
	float dc = length(VERTEX);
	float mm = micro * (1.0 - smoothstep(30.0, 80.0, dc));
	float a = texture(ondas, uv * 0.06 + vec2(TIME * 0.02, TIME * 0.013)).r;
	float b = texture(fino, uv * 0.22 - vec2(TIME * 0.017, -TIME * 0.025)).r;
	float corr = texture(ondas, uv * 0.012 + vec2(TIME * 0.004, -TIME * 0.003)).r;
	float h = a * 0.6 + b * 0.4;
	float t = smoothstep(0.0, 0.7, d);
	vec3 c = mix(vec3(0.42, 0.80, 0.74), vec3(0.07, 0.30, 0.56), t);
	c *= 0.92 + 0.16 * corr;
	c += (1.0 - smoothstep(0.0, 0.035, abs(h - 0.5))) * 0.12;
	c += smoothstep(0.78, 0.92, b) * 0.22 * (0.6 + 0.4 * sin(TIME * 2.0 + uv.x * 0.7));

	// ambiente microscópico (zoom na água): líquido turquesa, partículas, ondas e bolhas
	vec3 cm = mix(vec3(0.38, 0.74, 0.72), vec3(0.20, 0.55, 0.64), a);
	cm = mix(cm, vec3(0.45, 0.78, 0.60), smoothstep(0.55, 0.85, corr) * 0.5);
	cm += (1.0 - smoothstep(0.0, 0.03, abs(a - 0.5))) * 0.28;
	cm += (1.0 - smoothstep(0.0, 0.03, abs(b - 0.45))) * 0.2;
	vec2 q = uv * 0.12 + vec2(TIME * 0.02, TIME * 0.012);
	float pd = texture(pontos, q).r;
	float cor_r = texture(fino, q * 0.3).r;
	vec3 pc = 0.55 + 0.45 * cos(6.2831 * (cor_r * 1.6 + vec3(0.0, 0.33, 0.67)));
	cm += pc * (1.0 - smoothstep(0.03, 0.06, pd)) * 0.9;
	float rd = texture(pontos, uv * 0.025).r;
	float fase = fract(rd * 6.0 - TIME * 0.15);
	float anel = smoothstep(0.0, 0.07, fase) * (1.0 - smoothstep(0.07, 0.14, fase));
	anel *= 1.0 - smoothstep(0.15, 0.3, rd);
	float bd = texture(pontos, uv * 0.3 + vec2(0.37, 0.11)).r;
	float bolha = 1.0 - smoothstep(0.0, 0.012, abs(bd - 0.07));
	cm += vec3(1.0) * (anel * 0.3 + bolha * 0.35);
	c = mix(c, cm, mm);

	// espuma na praia, pulsando
	float lim = 0.10 + 0.04 * sin(TIME * 1.3 + uv.x * 0.6);
	float esp = 1.0 - smoothstep(0.0, lim, d + (b - 0.5) * 0.06);
	c = mix(c, vec3(1.0), esp * 0.8);
	float luz = 0.8 + 0.3 * max(dot(normalize(p), normalize(vec3(0.6, 0.5, 0.6))), 0.0);
	c *= luz;
	float rim = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 3.0);
	c += vec3(0.25, 0.5, 0.9) * rim * atm;
	float alfa = mix(0.22, 0.74, t);
	alfa = mix(alfa, mix(0.40, 0.62, t), mm);
	alfa = max(alfa, esp * 0.9);
	if (gelo > 0.5) {
		c = vec3(0.88, 0.94, 1.0) * (0.93 + 0.12 * h);
		alfa = 1.0;
	}
	if (d < 0.0) {
		discard;
	}
	ALBEDO = pow(c, vec3(2.2));
	ALPHA = alfa;
}
