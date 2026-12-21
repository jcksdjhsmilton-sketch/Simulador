shader_type canvas_item;
// Organelas e pecas das celulas (um MultiMesh so). dado.x = tipo:
// 1 parede, 2 matriz, 3 adesao, 4 cloroplasto, 5 mitocondria, 6 flagelo, 7 cilios,
// 8 receptor de luz, 9 vesicula, 10 armazenamento de agua, 11 nucleo de colonia
// cor.a = saude; dado.y = divisao (pecas do contorno), dado.z = semente
varying vec4 cor;
varying vec4 dado;
void vertex() {
	cor = COLOR;
	dado = INSTANCE_CUSTOM;
}
float smin2(float a, float b, float k) {
	float h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
	return mix(b, a, h) - k * h * (1.0 - h);
}
// distancia ao contorno da celula (igual ao shader da celula)
float corpo(vec2 p, float div) {
	float s = div * 0.36;
	float rr = 0.52 * (1.0 - 0.22 * div);
	float d1 = length(p - vec2(s, 0.0)) - rr;
	float d2 = length(p + vec2(s, 0.0)) - rr;
	return smin2(d1, d2, 0.12 * div + 0.0001);
}
float aa(float d, float w) {
	return 1.0 - smoothstep(-w, w, d);
}
void fragment() {
	vec2 p = UV * 2.0 - 1.0;
	int t = int(dado.x + 0.5);
	float seed = dado.z;
	vec3 c = vec3(0.0);
	float a = 0.0;
	if (t == 1) {
		// parede celular: casca grossa
		float d = corpo(p, dado.y);
		float anel = aa(abs(d - 0.030) - 0.028, 0.006);
		float fio = aa(abs(d - 0.030) - 0.005, 0.004);
		float tex = 0.85 + 0.15 * sin(atan(p.y, p.x) * 60.0 + seed * 10.0);
		c = mix(vec3(0.62, 0.52, 0.24), vec3(0.38, 0.30, 0.12), fio) * tex;
		a = anel * 0.95;
	} else if (t == 2) {
		// matriz extracelular: gel com fibras em volta
		float d = corpo(p, dado.y);
		float zona = smoothstep(0.02, 0.06, d) * (1.0 - smoothstep(0.17, 0.25, d));
		float ang = atan(p.y, p.x);
		float f1 = sin(ang * 36.0 + d * 40.0 + seed * 20.0 + sin(d * 25.0 + TIME * 0.5) * 1.2);
		float f2 = sin(ang * 23.0 - d * 33.0 + seed * 7.0);
		float fibra = smoothstep(0.80, 0.95, max(f1, f2));
		c = vec3(0.96, 0.89, 0.70);
		a = zona * (0.18 + 0.55 * fibra);
	} else if (t == 3) {
		// moleculas de adesao: hastes em Y na membrana
		float d = corpo(p, dado.y);
		float ang = atan(p.y, p.x);
		float setor = TAU / 14.0;
		float k = floor(ang / setor + 0.5);
		float tg = (ang - k * setor) * length(p);
		float haste = aa(max(abs(tg) - 0.007, abs(d - 0.040) - 0.040), 0.004);
		float pontas = aa(length(vec2(abs(tg) - 0.019, d - 0.090)) - 0.013, 0.004);
		c = vec3(1.0, 0.68, 0.12);
		a = max(haste, pontas);
	} else if (t == 4) {
		// cloroplasto verde com pilhas de tilacoides
		float d = length(p * vec2(1.0, 1.6)) - 0.90;
		vec3 verde = vec3(0.30, 0.70, 0.24);
		c = mix(verde, verde * 0.55, smoothstep(-0.25, 0.0, d));
		float gr = 0.0;
		for (int i = 0; i < 4; i++) {
			float gx = -0.52 + float(i) * 0.35;
			gr = max(gr, aa(length((p - vec2(gx, 0.0)) * vec2(1.0, 1.3)) - 0.16, 0.04));
		}
		c = mix(c, vec3(0.09, 0.38, 0.11), gr * 0.9);
		a = aa(d, 0.06);
	} else if (t == 5) {
		// mitocondria: feijao laranja com cristas
		float d = length(p * vec2(1.0, 2.0)) - 0.92;
		vec3 laranja = vec3(0.96, 0.45, 0.24);
		c = mix(laranja, laranja * 0.55, smoothstep(-0.22, 0.0, d));
		float crista = smoothstep(0.55, 0.9, abs(sin(p.x * 8.0 + seed * 5.0 + sin(p.y * 9.0))));
		crista *= (1.0 - smoothstep(-0.20, -0.08, d)) * (1.0 - smoothstep(0.20, 0.30, abs(p.y)));
		c = mix(c, vec3(0.55, 0.14, 0.08), crista * 0.85);
		a = aa(d, 0.06);
	} else if (t == 6) {
		// flagelo: cauda que bate atras da celula (quadro 2.2x maior)
		vec2 q = p * 2.2;
		float x = -q.x - 0.50;
		float onda = 0.09 * sin(x * 13.0 - TIME * 11.0 + seed * 6.0) * smoothstep(0.0, 0.25, x);
		float larg = mix(0.028, 0.009, clamp(x / 0.85, 0.0, 1.0));
		c = vec3(0.98, 0.93, 0.76);
		a = aa(max(abs(q.y - onda) - larg, max(-x, x - 0.85)), 0.006);
	} else if (t == 7) {
		// cilios: pelos curtos que ondulam
		float d = corpo(p, dado.y);
		float ang = atan(p.y, p.x);
		float setor = TAU / 36.0;
		float k = floor(ang / setor + 0.5);
		float vai = sin(TIME * 9.0 + k * 1.9 + seed * 12.0);
		float tg = (ang - k * setor) * length(p) - vai * 0.014 * clamp(d / 0.10, 0.0, 1.0);
		c = vec3(0.97, 0.95, 0.84);
		a = aa(max(abs(tg) - 0.0055, abs(d - 0.05) - 0.05), 0.003) * 0.95;
	} else if (t == 8) {
		// receptor de luz: mancha ocular vermelha
		float d = length(p) - 0.85;
		c = mix(vec3(0.88, 0.14, 0.08), vec3(0.45, 0.05, 0.04), smoothstep(-0.5, 0.0, d));
		c = mix(c, vec3(0.06, 0.01, 0.01), aa(length(p) - 0.36, 0.05));
		c = mix(c, vec3(1.0), aa(length(p - vec2(-0.3, -0.3)) - 0.15, 0.06));
		a = aa(d, 0.08);
	} else if (t == 9) {
		// vesicula secretoria: bolha roxa
		float d = length(p) - 0.85;
		vec3 roxo = vec3(0.70, 0.44, 0.88);
		c = mix(roxo, roxo * 0.6, smoothstep(-0.3, 0.0, d));
		c = mix(c, vec3(1.0), aa(length(p - vec2(-0.3, -0.3)) - 0.18, 0.08) * 0.75);
		a = aa(d, 0.08) * 0.85;
	} else if (t == 10) {
		// armazenamento de agua: vacuolo azul claro
		float d = length(p) - 0.90;
		float borda = smoothstep(-0.12, 0.0, d);
		c = mix(vec3(0.62, 0.85, 1.0), vec3(1.0), borda);
		float brilho = aa(length(p - vec2(-0.35, -0.35)) - 0.20, 0.10);
		c = mix(c, vec3(1.0), brilho * 0.7);
		a = aa(d, 0.05) * mix(0.55, 0.95, max(borda, brilho));
	} else {
		// nucleo de cada celula da colonia
		float d = length(p) - 0.85;
		c = mix(vec3(0.42, 0.32, 0.30), vec3(0.20, 0.13, 0.11), smoothstep(-0.6, 0.0, d));
		a = aa(d, 0.10) * 0.85;
	}
	if (a <= 0.004) {
		discard;
	}
	COLOR = vec4(c, a * mix(0.55, 1.0, cor.a));
}
