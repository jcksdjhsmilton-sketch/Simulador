shader_type canvas_item;
// Célula vista de cima: membrana, interior manchado, núcleo (dois quando está dividindo).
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
	float r0 = 0.52;
	float s = div * 0.36;
	float rr = r0 * (1.0 - 0.22 * div);
	float d1 = length(p - vec2(s, 0.0)) - rr;
	float d2 = length(p + vec2(s, 0.0)) - rr;
	float d = smin2(d1, d2, 0.12 * div + 0.0001);
	d += 0.012 * sin(atan(p.y, p.x) * 5.0 + TIME * 1.6 + seed * 20.0);
	float alfa = 1.0 - smoothstep(-0.012, 0.012, d);
	if (alfa <= 0.0) {
		discard;
	}
	vec2 q = p / (r0 + s);
	float z = sqrt(max(1.0 - dot(q, q) * 0.8, 0.0));
	vec3 n = normalize(vec3(q * 0.7, z));
	vec3 L = normalize(vec3(-0.4, -0.55, 0.75));
	float dif = 0.8 + 0.28 * dot(n, L);
	vec3 corpo = cor.rgb;
	float ru = vn(p * 7.0 + seed * 40.0);
	float ru2 = vn(p * 15.0 - seed * 23.0);
	vec3 interior = corpo * (0.9 + 0.1 * ru);
	interior = mix(interior, corpo * 0.74, smoothstep(0.62, 0.8, ru2) * 0.55);
	float mem = smoothstep(0.0, 0.08, -d);
	vec3 borda = mix(corpo, vec3(1.0, 0.97, 0.88), 0.35);
	vec3 c = mix(borda, interior, mem) * dif;
	vec2 off = (vec2(h21(vec2(seed, 1.0)), h21(vec2(seed, 2.0))) - 0.5) * 0.08;
	vec2 n1 = vec2(s, 0.0) + off;
	vec2 n2 = vec2(-s, 0.0) + off;
	float l1 = length(p - n1);
	float l2 = length(p - n2);
	float dn = min(l1, l2);
	vec2 nc = l1 < l2 ? n1 : n2;
	float rn = r0 * dado.x * 1.4;
	float nuc = 1.0 - smoothstep(rn - 0.015, rn + 0.015, dn);
	vec3 ncol = corpo * 0.5 + vec3(0.05, 0.03, 0.02);
	c = mix(c, ncol * (0.85 + 0.3 * (1.0 - dn / max(rn, 0.001))), nuc);
	float hl = (1.0 - smoothstep(0.0, rn * 0.45, length(p - nc - vec2(-0.35, -0.35) * rn))) * nuc;
	c += hl * 0.35;
	float esp = pow(max(dot(reflect(-L, n), vec3(0.0, 0.0, 1.0)), 0.0), 18.0) * 0.4 * mem;
	c += vec3(esp);
	float gray = dot(c, vec3(0.33));
	c = mix(vec3(gray), c, 0.55 + 0.45 * dado.w);
	float a = alfa * mix(0.55, 0.92, mem) * cor.a;
	COLOR = vec4(c, a);
}
