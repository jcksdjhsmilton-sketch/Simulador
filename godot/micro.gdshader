shader_type spatial;
render_mode unshaded, cull_disabled;
uniform sampler2D ondas : filter_linear_mipmap, repeat_enable;
uniform sampler2D fino : filter_linear_mipmap, repeat_enable;
uniform sampler2D pontos : filter_linear_mipmap, repeat_enable;
uniform vec3 origem = vec3(0.0);
uniform vec3 fundo = vec3(0.30, 0.58, 0.62);
varying vec3 p;
void vertex() {
	p = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz - origem;
}
void fragment() {
	vec2 uv = p.xz;
	float dc = length(VERTEX);
	float a = texture(ondas, uv * 0.03 + vec2(TIME * 0.012, TIME * 0.008)).r;
	float b = texture(fino, uv * 0.09 - vec2(TIME * 0.01, -TIME * 0.015)).r;
	float corr = texture(ondas, uv * 0.007 + vec2(TIME * 0.003, -TIME * 0.002)).r;
	vec3 c = mix(vec3(0.38, 0.74, 0.72), vec3(0.20, 0.55, 0.66), a);
	c = mix(c, vec3(0.50, 0.80, 0.58), smoothstep(0.55, 0.85, corr) * 0.5);
	c += (1.0 - smoothstep(0.0, 0.03, abs(a - 0.5))) * 0.30;
	c += (1.0 - smoothstep(0.0, 0.03, abs(b - 0.45))) * 0.22;

	// partículas coloridas (duas camadas, derivam devagar)
	vec2 q1 = uv * 0.05 + vec2(TIME * 0.006, TIME * 0.004);
	float d1 = texture(pontos, q1).r;
	vec3 pc1 = 0.55 + 0.45 * cos(6.2831 * (texture(fino, q1 * 0.4).r * 1.6 + vec3(0.0, 0.33, 0.67)));
	c += pc1 * (1.0 - smoothstep(0.04, 0.07, d1)) * 0.9;
	vec2 q2 = uv * 0.083 - vec2(TIME * 0.004, -TIME * 0.007) + vec2(0.31, 0.57);
	float d2 = texture(pontos, q2).r;
	vec3 pc2 = 0.55 + 0.45 * cos(6.2831 * (texture(fino, q2 * 0.4).r * 1.6 + vec3(0.2, 0.53, 0.87)));
	c += pc2 * (1.0 - smoothstep(0.03, 0.055, d2)) * 0.8;

	// ondas que se expandem e bolhas
	float rd = texture(pontos, uv * 0.008 + vec2(0.2, 0.7)).r;
	float fase = fract(rd * 6.0 - TIME * 0.12);
	float anel = smoothstep(0.0, 0.07, fase) * (1.0 - smoothstep(0.07, 0.14, fase));
	anel *= 1.0 - smoothstep(0.15, 0.32, rd);
	float bd = texture(pontos, uv * 0.03 + vec2(0.37, 0.11)).r;
	float mask = smoothstep(0.55, 0.7, texture(ondas, uv * 0.02 + vec2(3.3, 1.7)).r);
	float bolha = (1.0 - smoothstep(0.0, 0.012, abs(bd - 0.07))) * mask;
	c += vec3(1.0) * (anel * 0.3 + bolha * 0.45);

	c = mix(c, fundo, smoothstep(120.0, 300.0, dc));
	ALBEDO = pow(c, vec3(2.2));
}
