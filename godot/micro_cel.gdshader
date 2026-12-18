shader_type canvas_item;
// Célula vista de cima, plana e translúcida (como nas fotos): membrana fina, citoplasma granulado,
// organelas (mais quando tem energia), núcleo(s) e, por cima (outro MultiMesh), as moléculas de dentro.
// cor.rgb = mistura das moléculas que a célula tem dentro; cor.a = saúde
// dado: x = tamanho do núcleo, y = progresso da divisão, z = semente, w = energia
varying vec4 cor;
varying vec4 dado;
void vertex() {
	cor = COLOR;
	dado = INSTANCE_CUSTOM;
}
float h21(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}
float vn(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(h21(i), h21(i + vec2(1.0, 0.0)), f.x), mix(h21(i + vec2(0.0, 1.0)), h21(i + vec2(1.0, 1.0)), f.x), f.y);
}
float smin2(float a, float b, float k) {
	float h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
	return mix(b, a, h) - k * h * (1.0 - h);
}
void fragment() {
	vec2 p = UV * 2.0 - 1.0;
	float div = dado.y;
	float seed = dado.z;
	float en = dado.w;
	float r0 = 0.52;
	float s = div * 0.36;
	float rr = r0 * (1.0 - 0.22 * div);
	float d1 = length(p - vec2(s, 0.0)) - rr;
	float d2 = length(p + vec2(s, 0.0)) - rr;
	float d = smin2(d1, d2, 0.12 * div + 0.0001);
	d += 0.010 * sin(atan(p.y, p.x) * 5.0 + TIME * 1.4 + seed * 20.0);
	float alfa = 1.0 - smoothstep(-0.008, 0.010, d);
	if (alfa <= 0.0) {
		discard;
	}
	float dentro = -d;
	vec3 corpo = cor.rgb;
	// citoplasma granulado
	float g1 = vn(p * 9.0 + seed * 31.0);
	float g2 = vn(p * 24.0 - seed * 17.0);
	vec3 cito = corpo * (0.94 + 0.10 * g1);
	cito = mix(cito, corpo * 0.78, smoothstep(0.55, 0.85, g2) * 0.4);
	// organelas (vesiculas): mais ativas quando a celula tem energia
	float org = 0.0;
	for (int i = 0; i < 8; i++) {
		float fi = float(i);
		vec2 c = (vec2(h21(vec2(seed * 7.0 + fi, 1.3)), h21(vec2(seed * 5.0 + fi, 9.1))) - 0.5) * 1.5 * r0;
		c.x += sign(c.x) * s * step(0.0001, div);
		float rad = 0.030 + 0.030 * h21(vec2(fi, seed));
		float act = step(fi, 2.0 + 5.0 * en);
		float dd = length((p - c) * vec2(1.0, 1.5)) - rad;
		org = max(org, (1.0 - smoothstep(-0.004, 0.010, dd)) * act);
	}
	vec3 orgc = corpo * 0.60 + vec3(0.07, 0.04, 0.0);
	vec3 c = mix(cito, orgc, org * 0.9);
	// nucleo(s)
	vec2 off = (vec2(h21(vec2(seed, 1.0)), h21(vec2(seed, 2.0))) - 0.5) * 0.08;
	vec2 n1 = vec2(s, 0.0) + off;
	vec2 n2 = vec2(-s, 0.0) + off;
	float l1 = length(p - n1);
	float l2 = length(p - n2);
	float dn = min(l1, l2);
	vec2 nc = l1 < l2 ? n1 : n2;
	float rn = r0 * dado.x * 1.5;
	float nuc = 1.0 - smoothstep(rn - 0.010, rn + 0.010, dn);
	vec3 ncol = corpo * 0.45 + vec3(0.06, 0.035, 0.02);
	vec3 nin = mix(ncol * 1.3, ncol, smoothstep(0.0, rn, dn));
	c = mix(c, nin, nuc);
	float nucleolo = 1.0 - smoothstep(rn * 0.28, rn * 0.36, length(p - nc - vec2(0.15, 0.1) * rn));
	c = mix(c, ncol * 0.65, nucleolo * nuc * 0.8);
	c += (1.0 - smoothstep(0.0, rn * 0.22, length(p - nc - vec2(-0.3, -0.3) * rn))) * 0.22 * nuc;
	// membrana: contorno escuro fino + halo claro por dentro
	float anel = 1.0 - smoothstep(0.0, 0.030, dentro);
	c = mix(c, corpo * 0.50, anel * 0.75);
	float halo = smoothstep(0.030, 0.070, dentro) * (1.0 - smoothstep(0.070, 0.130, dentro));
	c = mix(c, vec3(1.0, 0.97, 0.88), halo * 0.22);
	// energia baixa: cor lavada
	float gray = dot(c, vec3(0.33));
	c = mix(vec3(gray), c, 0.55 + 0.45 * en);
	float a = alfa * mix(0.92, 0.58, smoothstep(0.08, 0.32, dentro)) * cor.a;
	COLOR = vec4(c, a);
}
