shader_type spatial;
render_mode unshaded, cull_disabled;
uniform sampler2D manchas : filter_linear_mipmap, repeat_enable;
uniform sampler2D rachas : filter_linear_mipmap, repeat_enable;
uniform float atm = 1.0;
uniform float nivel = -1.0;
uniform float temp = 1200.0;
uniform float veg = 0.0;
uniform float micro = 0.0;
varying vec3 p;
varying vec3 nm;
void vertex() {
	p = VERTEX;
	nm = NORMAL;
}
void fragment() {
	float h = UV.x;
	float mv = UV.y;
	vec2 uv = p.xy + p.z * vec2(0.71, 0.53);
	float dc = length(VERTEX);
	float perto = 1.0 - smoothstep(8.0, 70.0, dc);
	float y2 = (p.y * p.y) / dot(p, p);
	float lt = temp - 50.0 * y2;
	float rel = h - nivel;
	float manch = smoothstep(0.48, 0.52, texture(manchas, uv * 0.03).r);
	float grande = texture(manchas, uv * 0.45).r;
	float fluxo = texture(manchas, uv * 0.05 + vec2(TIME * 0.01, TIME * 0.007)).r;
	float rach = texture(rachas, uv * 0.05).r;
	float rachg = texture(rachas, uv * 0.012).r;
	float fino = smoothstep(0.02, 0.1, texture(rachas, uv * 0.22).r);
	float caus = 1.0 - smoothstep(0.0, 0.12, texture(rachas, uv * 0.3 + vec2(TIME * 0.01, -TIME * 0.008)).r);
	float seco = 1.0 - clamp(veg * mv * 2.0, 0.0, 1.0);

	// terra firme
	float alt = clamp(rel / 1.2, 0.0, 1.0);
	vec3 terr = mix(vec3(0.45, 0.38, 0.30), vec3(0.55, 0.55, 0.57), alt);
	terr = mix(terr, vec3(0.95, 0.96, 1.0), step(0.9, rel));
	terr = mix(terr, vec3(0.20, 0.50, 0.17), clamp(veg * mv * (1.0 - alt * 0.6), 0.0, 1.0));
	terr = mix(vec3(0.78, 0.72, 0.50), terr, smoothstep(0.05, 0.09, rel));
	terr *= 0.9 + 0.18 * manch;
	terr *= 1.0 + perto * (grande - 0.5) * 0.4;
	terr *= mix(1.0, mix(0.7, 1.0, smoothstep(0.02, 0.1, rach)), seco);
	terr *= mix(1.0, mix(0.8, 1.0, fino), perto * seco);
	terr = mix(terr, vec3(0.93, 0.95, 0.98), 1.0 - step(-2.0, lt));

	// fundo do mar (visto através da água)
	float prof = clamp(-rel * 1.5, 0.0, 1.0);
	vec3 mar = mix(vec3(0.66, 0.62, 0.45), vec3(0.16, 0.20, 0.28), prof);
	mar += caus * 0.07;
	float mm = micro * (1.0 - smoothstep(30.0, 80.0, dc));
	mar = mix(mar, vec3(0.30, 0.62, 0.66), mm * 0.85);

	vec3 c = mix(mar, terr, step(0.0, rel));
	c += (COLOR.r - 0.5) * 0.1;

	// lava animada (planeta jovem)
	float hot = clamp((temp - 150.0) / 250.0, 0.0, 1.0);
	float crack = max(1.0 - smoothstep(0.0, 0.18, rach), 1.0 - smoothstep(0.0, 0.15, rachg));
	float lm = clamp(COLOR.g * 0.6 + fluxo * 0.5 + crack * 0.7, 0.0, 1.0);
	vec3 lav = mix(vec3(0.13, 0.09, 0.08), vec3(1.0, 0.38, 0.05), lm * hot);
	lav += vec3(1.0, 0.65, 0.2) * crack * hot * 0.3 * (0.75 + 0.25 * sin(TIME * 1.7 + uv.x * 0.3));
	float qmag = smoothstep(110.0, 190.0, temp);
	c = mix(c, lav, qmag);

	float luz = 0.7 + 0.35 * max(dot(normalize(nm), normalize(vec3(0.6, 0.5, 0.6))), 0.0);
	float rim = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 3.0);
	vec3 rc = mix(vec3(0.25, 0.5, 0.9), vec3(0.9, 0.3, 0.08), qmag);
	c = c * luz + rc * rim * atm;
	ALBEDO = pow(c, vec3(2.2));
}
