//! Núcleo da simulação (Rust puro, sem tipos do Godot).
//! Planeta procedural por seed, evolução geológica em anos reais, vida com mutações aleatórias.
//! O "sabor" de cada planeta (rochas, líquido, pigmento, eventos, formas de animal) vem do
//! catálogo de possibilidades (crate `catalogo`): aleatoriedade real dentro de uma lista enorme.

use catalogo::{Sabor, C_ANIMAL, C_EVENTO, C_PLANTA};
use std::collections::HashMap;
use std::f32::consts::PI;

pub type V3 = [f32; 3];

pub const RAIO: f32 = 100.0;
pub const AMP: f32 = 5.0;
pub const CAP: usize = 800;
pub const G: i32 = 8; // chunks por lado de cada face do cubo
pub const V: usize = 17; // vértices por lado de cada chunk
/// máximo de "anos biológicos" simulados por chamada (a geologia anda em anos reais)
pub const BIO_MAX: f64 = 50.0;

pub const N_STATS: usize = 16;
pub const S_VIDA: usize = 0;
pub const S_FOLEGO: usize = 1;
pub const S_ESTOMAGO: usize = 2;
pub const S_INTELIGENCIA: usize = 3;
pub const S_OSSOS: usize = 4; // fragilidade dos ossos
pub const S_VELOCIDADE: usize = 5;
pub const S_TAMANHO: usize = 6;
pub const S_VISAO: usize = 7;
pub const S_FOTO: usize = 8;
pub const S_COMPLEX: usize = 9;
pub const S_DECOMP: usize = 10;
pub const S_RCALOR: usize = 11;
pub const S_RFRIO: usize = 12;
pub const S_FERT: usize = 13;
pub const S_LONG: usize = 14;
pub const S_AGRESS: usize = 15;

pub const T_MOLECULA: u8 = 0;
pub const T_CELULA: u8 = 1;
pub const T_ANIMAL: u8 = 2;
pub const T_PLANTA: u8 = 3;
pub const T_ARVORE: u8 = 4;
pub const T_FUNGO: u8 = 5;

// ---------- matemática de vetores ----------
#[inline]
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
#[inline]
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
#[inline]
fn mul(a: V3, s: f32) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
#[inline]
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
#[inline]
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: V3) -> V3 {
    let l = dot(a, a).sqrt();
    if l < 1e-9 {
        [0.0, 1.0, 0.0]
    } else {
        [a[0] / l, a[1] / l, a[2] / l]
    }
}
fn mix(a: V3, b: V3, t: f32) -> V3 {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}
/// distância (corda) entre dois pontos da esfera unitária, em unidades do mundo
fn dist(a: V3, b: V3) -> f32 {
    let d = sub(a, b);
    dot(d, d).sqrt() * RAIO
}
fn base_tang(d: V3) -> (V3, V3) {
    let up = if d[1].abs() < 0.95 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let t1 = norm(cross(up, d));
    let t2 = cross(d, t1);
    (t1, t2)
}
fn rumo_para(d: V3, alvo: V3) -> f32 {
    let (t1, t2) = base_tang(d);
    let t = sub(alvo, mul(d, dot(alvo, d)));
    dot(t, t2).atan2(dot(t, t1))
}

/// texto legível para anos (de dias a bilhões de anos)
pub fn fmt_anos(a: f64) -> String {
    if a >= 1.0e9 {
        format!("{:.2} bilhões de anos", a / 1.0e9)
    } else if a >= 1.0e6 {
        format!("{:.1} milhões de anos", a / 1.0e6)
    } else if a >= 1.0e3 {
        format!("{:.1} mil anos", a / 1.0e3)
    } else if a >= 1.0 {
        format!("{:.0} anos", a)
    } else {
        format!("{:.0} dias", a * 365.25)
    }
}

// ---------- aleatório ----------
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Rng {
        let mut r = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03);
        if r.0 == 0 {
            r.0 = 0x1234_5678_9ABC_DEF1;
        }
        for _ in 0..4 {
            r.prox();
        }
        r
    }
    pub fn prox(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn f(&mut self) -> f32 {
        ((self.prox() >> 40) as f32) / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn idx(&mut self, n: usize) -> usize {
        (self.prox() % (n.max(1) as u64)) as usize
    }
    pub fn gauss(&mut self) -> f32 {
        let a = self.f();
        let b = self.f();
        let c = self.f();
        let d = self.f();
        (a + b + c + d - 2.0) * 1.7
    }
    pub fn dir(&mut self) -> V3 {
        let a = self.gauss();
        let b = self.gauss();
        let c = self.gauss();
        norm([a, b, c])
    }
}

// ---------- ruído ----------
fn hash3(seed: u32, x: i32, y: i32, z: i32) -> f32 {
    let mut h = seed
        ^ (x as u32).wrapping_mul(0x27d4_eb2d)
        ^ (y as u32).wrapping_mul(0x1656_67b1)
        ^ (z as u32).wrapping_mul(0x9e37_79b1);
    h ^= h >> 15;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    ((h & 0x00FF_FFFF) as f32) / 8_388_608.0 - 1.0
}
fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}
pub fn value_noise(seed: u32, p: V3) -> f32 {
    let x0 = p[0].floor();
    let y0 = p[1].floor();
    let z0 = p[2].floor();
    let (xi, yi, zi) = (x0 as i32, y0 as i32, z0 as i32);
    let fx = smooth(p[0] - x0);
    let fy = smooth(p[1] - y0);
    let fz = smooth(p[2] - z0);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let c000 = hash3(seed, xi, yi, zi);
    let c100 = hash3(seed, xi + 1, yi, zi);
    let c010 = hash3(seed, xi, yi + 1, zi);
    let c110 = hash3(seed, xi + 1, yi + 1, zi);
    let c001 = hash3(seed, xi, yi, zi + 1);
    let c101 = hash3(seed, xi + 1, yi, zi + 1);
    let c011 = hash3(seed, xi, yi + 1, zi + 1);
    let c111 = hash3(seed, xi + 1, yi + 1, zi + 1);
    let x00 = l(c000, c100, fx);
    let x10 = l(c010, c110, fx);
    let x01 = l(c001, c101, fx);
    let x11 = l(c011, c111, fx);
    let y_a = l(x00, x10, fy);
    let y_b = l(x01, x11, fy);
    l(y_a, y_b, fz)
}
pub fn fbm(seed: u32, p: V3, oct: u32) -> f32 {
    let mut a = 1.0f32;
    let mut f = 1.0f32;
    let mut s = 0.0f32;
    let mut n = 0.0f32;
    for o in 0..oct {
        s += a * value_noise(seed.wrapping_add(o * 1013), [p[0] * f, p[1] * f, p[2] * f]);
        n += a;
        a *= 0.5;
        f *= 2.0;
    }
    s / n
}

// ---------- entidades ----------
#[derive(Clone, Copy)]
pub struct Entidade {
    pub tipo: u8,
    pub variante: u8, // animal: 0 terrestre, 1 peixe, 2 fora da Terra
    pub dir: V3,
    pub h: f32,
    pub energia: f32,
    pub idade: f32,
    pub rumo: f32,
    pub stats: [f32; N_STATS],
    /// id da forma no catálogo (animal: plano corporal + locomoção; planta: formato)
    pub forma: u16,
}

pub fn stats_base(rng: &mut Rng) -> [f32; N_STATS] {
    let mut s = [0.0f32; N_STATS];
    for v in s.iter_mut() {
        *v = rng.range(0.05, 0.35);
    }
    s
}
fn stats_celula(rng: &mut Rng) -> [f32; N_STATS] {
    let mut s = stats_base(rng);
    s[S_FOTO] = rng.range(0.1, 0.5);
    s[S_COMPLEX] = rng.range(0.05, 0.3);
    s
}

/// Mutação realmente aleatória: lista 1 = qual status muta (16 status),
/// lista 2 = que tipo de efeito acontece (6 efeitos).
pub fn mutar(e: &mut Entidade, rng: &mut Rng, intens: f32) {
    let n = 1 + rng.idx(3);
    for _ in 0..n {
        let i = rng.idx(N_STATS);
        match rng.idx(6) {
            0 => e.stats[i] += rng.f() * 0.25 * intens,
            1 => e.stats[i] -= rng.f() * 0.25 * intens,
            2 => e.stats[i] = 1.0 - e.stats[i],
            3 => {
                let j = rng.idx(N_STATS);
                e.stats.swap(i, j);
            }
            4 => e.stats[i] = rng.f(),
            _ => e.stats[i] += rng.gauss() * 0.12 * intens,
        }
        e.stats[i] = e.stats[i].clamp(0.0, 1.0);
    }
}

pub fn terreno_ok(tipo: u8, variante: u8, h: f32, s: f32) -> bool {
    match tipo {
        T_MOLECULA | T_CELULA => h < s,
        T_ANIMAL => match variante {
            0 => h >= s - 0.12,
            1 => h < s,
            _ => true,
        },
        T_ARVORE => h >= s,
        _ => h >= s - 0.25, // planta, fungo
    }
}

fn promover(e: &mut Entidade, s: f32, rng: &mut Rng) {
    let st = e.stats;
    let mut t = e.tipo;
    let mut v = e.variante;
    match e.tipo {
        T_CELULA => {
            if st[S_COMPLEX] > 0.8 && st[S_INTELIGENCIA] > 0.15 {
                t = T_ANIMAL;
                v = 1;
            } else if st[S_FOTO] > 0.8 && st[S_COMPLEX] > 0.3 {
                t = T_PLANTA;
            } else if st[S_DECOMP] > 0.8 && st[S_FOTO] < 0.45 {
                t = T_FUNGO;
            }
        }
        T_PLANTA => {
            if st[S_TAMANHO] > 0.9 {
                t = T_ARVORE;
            }
        }
        T_ANIMAL => {
            if v == 1 && st[S_FOLEGO] > 0.75 {
                v = 0;
            } else if v != 2 && st[S_INTELIGENCIA] > 0.85 && rng.f() < 0.05 {
                v = 2;
            }
        }
        _ => {}
    }
    if (t != e.tipo || v != e.variante) && terreno_ok(t, v, e.h, s) {
        e.tipo = t;
        e.variante = v;
        if t == T_ANIMAL {
            e.forma = catalogo::forma_animal(rng.f(), v);
        } else if t == T_PLANTA {
            e.forma = catalogo::forma_planta(rng.f());
        }
    }
}

/// garante que a forma do animal combina com onde ele vive (peixe nada, bicho de terra não)
fn coerente(e: &mut Entidade, rng: &mut Rng) {
    if e.tipo != T_ANIMAL {
        return;
    }
    let it = catalogo::item(e.forma);
    if it.cat != C_ANIMAL {
        e.forma = catalogo::forma_animal(rng.f(), e.variante);
        return;
    }
    let nada = it.tag == 0;
    let ok = match e.variante {
        1 => nada,
        0 => !nada,
        _ => true,
    };
    if !ok {
        e.forma = catalogo::forma_animal(rng.f(), e.variante);
    }
}

// ---------- grade espacial (IA leve) ----------
#[derive(Default)]
struct Grade {
    m: HashMap<i32, Vec<u32>>,
}
impl Grade {
    fn cel(d: V3) -> (i32, i32, i32) {
        let q = |x: f32| (((x + 1.0) * 6.0) as i32).clamp(0, 11);
        (q(d[0]), q(d[1]), q(d[2]))
    }
    fn add(&mut self, id: u32, d: V3) {
        let (x, y, z) = Grade::cel(d);
        self.m.entry(x * 144 + y * 12 + z).or_default().push(id);
    }
}

// ---------- mundo ----------
#[derive(Clone, Copy)]
pub struct Params {
    pub inclinacao: f32,
    pub lua: f32,
    pub nucleo: f32,
    pub reflexao: f32,
    pub chuva: f32,
    pub mutacao: f32,
}

pub struct Mundo {
    pub seed: i64,
    pub nseed: u32,
    pub p: Params,
    /// idade do planeta em anos reais
    pub idade: f64,
    pub temp: f32,
    pub agua: f32,
    pub habit: f32,
    pub veg: f32,
    pub ents: Vec<Entidade>,
    pub rng: Rng,
    pub limite: usize,
    pub versao: u32,
    pub bucket: (i32, i32, i32),
    pub cont: [u32; 6],
    pub cv: Vec<V3>,
    pub cn: Vec<V3>,
    pub cc: Vec<V3>,
    pub ci: Vec<i32>,
    /// anos acumulados com o planeta habitável
    pub anos_hab: f64,
    /// anos habitáveis necessários para a vida surgir sozinha
    pub espera: f64,
    /// constante de tempo do resfriamento (anos)
    pub tau_t: f64,
    /// o que o catálogo sorteou para este planeta (rochas, líquido, pigmento...)
    pub sabor: Sabor,
    /// último evento aleatório (impacto, vulcão, glaciação...)
    pub evento: String,
}

impl Default for Mundo {
    fn default() -> Self {
        Mundo::novo(1)
    }
}

fn cubo(face: i32, u: f32, v: f32) -> V3 {
    let p = match face {
        0 => [1.0, v, -u],
        1 => [-1.0, v, u],
        2 => [u, 1.0, -v],
        3 => [u, -1.0, v],
        4 => [u, v, 1.0],
        _ => [-u, v, -1.0],
    };
    norm(p)
}
pub fn chunk_dir(face: i32, fu: f32, fv: f32) -> V3 {
    let u = ((fu * 2.0 - 1.0) * 0.785_398).tan();
    let v = ((fv * 2.0 - 1.0) * 0.785_398).tan();
    cubo(face, u, v)
}
pub fn chunk_centro(face: i32, cx: i32, cy: i32) -> V3 {
    let gf = G as f32;
    chunk_dir(face, (cx as f32 + 0.5) / gf, (cy as f32 + 0.5) / gf)
}

impl Mundo {
    pub fn novo(seed: i64) -> Mundo {
        let mut r = Rng::new(seed as u64);
        let p = Params {
            inclinacao: r.range(0.0, 50.0),
            lua: if r.f() < 0.5 { 1.0 } else { 0.0 },
            nucleo: r.range(2500.0, 6500.0),
            reflexao: r.range(0.15, 0.55),
            chuva: r.range(0.25, 0.85),
            mutacao: r.range(0.2, 0.6),
        };
        let ta = -50.0 + 110.0 * (1.0 - p.reflexao) + (p.nucleo - 4000.0) / 120.0 - p.chuva * 8.0;
        let su = seed as u64;
        let sabor = Sabor::sortear(su, ta);
        let espera = (r.range(30.0e6, 200.0e6) * sabor.k_vida) as f64;
        let tau_t = (r.range(80.0e6, 180.0e6) * sabor.k_tau) as f64;
        let nseed = ((su ^ (su >> 32)) as u32).wrapping_mul(2_654_435_761);
        // planeta recém-formado: superfície de magma
        let temp = 1200.0 + (p.nucleo - 1000.0) * 0.15;
        let mut m = Mundo {
            seed,
            nseed,
            p,
            idade: 0.0,
            temp,
            agua: 0.0,
            habit: 0.0,
            veg: 0.0,
            ents: Vec::new(),
            rng: r,
            limite: 600,
            versao: 1,
            bucket: (0, 0, 0),
            cont: [0; 6],
            cv: Vec::new(),
            cn: Vec::new(),
            cc: Vec::new(),
            ci: Vec::new(),
            anos_hab: 0.0,
            espera,
            tau_t,
            sabor,
            evento: String::new(),
        };
        m.atualizar_bucket();
        m
    }

    pub fn get_param(&self, i: i32) -> f32 {
        match i {
            0 => self.p.inclinacao,
            1 => self.p.lua,
            2 => self.p.nucleo,
            3 => self.p.reflexao,
            4 => self.p.chuva,
            _ => self.p.mutacao,
        }
    }
    pub fn set_param(&mut self, i: i32, v: f32) {
        match i {
            0 => self.p.inclinacao = v.clamp(0.0, 90.0),
            1 => self.p.lua = if v >= 0.5 { 1.0 } else { 0.0 },
            2 => self.p.nucleo = v.clamp(1000.0, 8000.0),
            3 => self.p.reflexao = v.clamp(0.0, 0.95),
            4 => self.p.chuva = v.clamp(0.0, 1.0),
            _ => self.p.mutacao = v.clamp(0.0, 1.0),
        }
    }

    pub fn temp_alvo(&self) -> f32 {
        -50.0 + 110.0 * (1.0 - self.p.reflexao) + (self.p.nucleo - 4000.0) / 120.0 - self.p.chuva * 8.0
    }
    pub fn temp_local(&self, temp: f32, y: f32) -> f32 {
        temp - 50.0 * y * y
    }
    pub fn nivel_mar(&self) -> f32 {
        -1.0 + 2.0 * self.agua
    }
    pub fn altura(&self, d: V3) -> f32 {
        let c = fbm(self.nseed, [d[0] * 1.3, d[1] * 1.3, d[2] * 1.3], 3);
        let f = fbm(
            self.nseed ^ 0x5bd1_e995,
            [d[0] * 4.0 + 7.3, d[1] * 4.0 - 3.1, d[2] * 4.0 + 1.7],
            4,
        );
        (c * 2.0 + f * 0.6).clamp(-1.0, 1.0)
    }

    /// cor do terreno: rochas, líquido e pigmento vêm do sabor sorteado no catálogo
    pub fn cor(&self, h: f32, s: f32, d: V3) -> V3 {
        let sab = &self.sabor;
        let var = value_noise(self.nseed ^ 0xA5A5, [d[0] * 70.0, d[1] * 70.0, d[2] * 70.0]) * 0.05;
        let lt = self.temp_local(self.temp, d[1]);
        let tem_liq = self.agua > 0.03;
        let gelo = tem_liq && lt < sab.liq_tmin;
        let c: V3 = if self.temp > sab.liq_tmax.max(150.0) {
            let m = (fbm(self.nseed ^ 0x77, [d[0] * 7.0, d[1] * 7.0, d[2] * 7.0], 3) * 1.6 + 0.5)
                .clamp(0.0, 1.0);
            let hot = ((self.temp - 150.0) / 250.0).clamp(0.0, 1.0);
            mix([0.13, 0.09, 0.08], [1.0, 0.38, 0.05], m * hot)
        } else if h < s {
            if gelo {
                mix(sab.liq_cor, [0.95, 0.97, 1.0], 0.75)
            } else {
                let prof = ((s - h) * 1.5).clamp(0.0, 1.0);
                mix(sab.liq_cor, mul(sab.liq_cor, 0.3), prof)
            }
        } else {
            let rel = h - s;
            if gelo {
                mix([0.93, 0.95, 0.98], sab.liq_cor, 0.12)
            } else if rel < 0.07 && tem_liq {
                mix(sab.rocha_cor[3], [0.9, 0.85, 0.7], 0.55)
            } else {
                let alt = (rel / 1.2).clamp(0.0, 1.0);
                let mut c = mix(sab.rocha_cor[0], sab.rocha_cor[1], alt);
                let p2 = (fbm(self.nseed ^ 0x2B, [d[0] * 6.0, d[1] * 6.0, d[2] * 6.0], 3) * 1.4 + 0.5)
                    .clamp(0.0, 1.0);
                c = mix(c, sab.rocha_cor[2], p2 * 0.6);
                if rel > 0.9 {
                    let topo = if tem_liq { [0.95, 0.96, 1.0] } else { sab.rocha_cor[3] };
                    c = mix(c, topo, 0.9);
                }
                let patch =
                    (fbm(self.nseed ^ 0x31, [d[0] * 9.0, d[1] * 9.0, d[2] * 9.0], 3) * 1.5 + 0.75)
                        .clamp(0.0, 1.0);
                mix(c, sab.pig_cor, self.veg * patch * (1.0 - alt * 0.6))
            }
        };
        [
            (c[0] + var).clamp(0.0, 1.0),
            (c[1] + var).clamp(0.0, 1.0),
            (c[2] + var).clamp(0.0, 1.0),
        ]
    }

    // ----- chunks (versão simples, usada nos testes) -----
    pub fn gerar_chunk(&mut self, face: i32, cx: i32, cy: i32) {
        let n = V;
        let b = n + 2;
        let s = self.nivel_mar();
        let gf = G as f32;
        let mut pos = vec![[0f32; 3]; b * b];
        let mut dirs = vec![[0f32; 3]; b * b];
        let mut hs = vec![0f32; b * b];
        for j in 0..b {
            for i in 0..b {
                let fu = (cx as f32 + (i as f32 - 1.0) / ((n - 1) as f32)) / gf;
                let fv = (cy as f32 + (j as f32 - 1.0) / ((n - 1) as f32)) / gf;
                let d = chunk_dir(face, fu, fv);
                let h = self.altura(d);
                let r = RAIO + h.max(s) * AMP;
                pos[j * b + i] = mul(d, r);
                dirs[j * b + i] = d;
                hs[j * b + i] = h;
            }
        }
        self.cv.clear();
        self.cn.clear();
        self.cc.clear();
        self.ci.clear();
        for j in 1..=n {
            for i in 1..=n {
                let k = j * b + i;
                let du = sub(pos[k + 1], pos[k - 1]);
                let dv = sub(pos[k + b], pos[k - b]);
                let mut nr = norm(cross(du, dv));
                if dot(nr, dirs[k]) < 0.0 {
                    nr = mul(nr, -1.0);
                }
                let c = self.cor(hs[k], s, dirs[k]);
                self.cv.push(pos[k]);
                self.cn.push(nr);
                self.cc.push(c);
            }
        }
        for j in 0..(n - 1) {
            for i in 0..(n - 1) {
                let a = (j * n + i) as i32;
                let bb = a + 1;
                let c = a + n as i32;
                let d = c + 1;
                self.tri(a, bb, c);
                self.tri(bb, d, c);
            }
        }
    }
    fn tri(&mut self, a: i32, b: i32, c: i32) {
        let pa = self.cv[a as usize];
        let pb = self.cv[b as usize];
        let pc = self.cv[c as usize];
        let nrm = cross(sub(pb, pa), sub(pc, pa));
        // Godot: face frontal = sentido horário visto de fora
        if dot(nrm, pa) > 0.0 {
            self.ci.extend_from_slice(&[a, c, b]);
        } else {
            self.ci.extend_from_slice(&[a, b, c]);
        }
    }

    // ----- tempo -----
    /// Avança `anos` anos reais. A geologia (resfriamento, líquido, eventos) usa o tempo real;
    /// a biologia roda no máximo BIO_MAX anos-biológicos por chamada.
    pub fn avancar(&mut self, anos: f64) {
        if anos <= 0.0 {
            return;
        }
        self.fisica(anos);
        let bio = anos.min(BIO_MAX);
        let n = ((bio / 0.5).ceil() as usize).clamp(1, 8);
        let dt = (bio / (n as f64)) as f32;
        for _ in 0..n {
            self.tick_bio(dt);
        }
        self.idade += anos;
    }

    /// sorteia um evento do catálogo (impacto, vulcão, glaciação...) e aplica seus efeitos
    fn evento_aleatorio(&mut self) {
        let ev = catalogo::escolher(C_EVENTO, self.rng.f(), |_| 1.0);
        self.temp = (self.temp + ev.a).clamp(-200.0, 3000.0);
        self.agua = (self.agua + ev.b).clamp(0.0, 1.0);
        let mort = ev.c;
        if mort > 0.0 {
            for e in self.ents.iter_mut() {
                if self.rng.f() < mort {
                    e.energia = -1.0;
                }
            }
        }
        self.evento = format!("{} ({})", ev.nome, fmt_anos(self.idade));
    }

    fn fisica(&mut self, anos: f64) {
        // eventos aleatórios: quantos acontecem depende da taxa deste planeta
        let lam = (self.sabor.taxa_evento as f64) * anos / 1.0e9;
        let mut ne = lam.floor() as usize;
        if (self.rng.f() as f64) < lam.fract() {
            ne += 1;
        }
        for _ in 0..ne.min(3) {
            self.evento_aleatorio();
        }

        let alvo = self.temp_alvo() as f64;
        let k = 1.0 - (-anos / self.tau_t).exp();
        let t = self.temp as f64;
        self.temp = (t + (alvo - t) * k) as f32;
        if self.temp < self.sabor.liq_tmax {
            let amax = ((self.sabor.amax * (0.5 + self.p.chuva)).min(0.95)) as f64;
            let tau_w = 150.0e6 * (self.sabor.k_tau as f64) / (0.4 + self.p.chuva as f64);
            let kw = 1.0 - (-anos / tau_w).exp();
            let a = self.agua as f64;
            self.agua = (a + (amax - a) * kw) as f32;
        } else {
            let kw = 1.0 - (-anos / 20.0e6).exp();
            let a = self.agua as f64;
            self.agua = (a - a * kw) as f32;
        }
        self.agua = self.agua.clamp(0.0, 1.0);

        let tf = (-((self.temp - self.sabor.tc) / self.sabor.tw).powi(2)).exp();
        let wf = (self.agua / 0.25).clamp(0.0, 1.0);
        let est = (if self.p.lua > 0.5 { 1.0 } else { 0.8 })
            * (1.0 - ((self.p.inclinacao - 23.0) / 50.0).abs().min(1.0) * 0.3);
        self.habit = tf * wf * est * (0.25 + 0.75 * self.sabor.liq_vida);
        if self.habit > 0.4 {
            self.anos_hab += anos;
        }
    }

    fn tick_bio(&mut self, dt: f32) {
        self.gerar_espontanea(dt);
        self.atualizar(dt);
    }

    fn atualizar_bucket(&mut self) {
        let tb = if self.temp > 150.0 {
            1000 + (self.temp / 25.0) as i32
        } else {
            (self.temp / 8.0).round() as i32
        };
        let b = (
            tb,
            (self.agua * 20.0).round() as i32,
            (self.veg * 10.0).round() as i32,
        );
        if b != self.bucket {
            self.bucket = b;
            self.versao = self.versao.wrapping_add(1);
        }
    }

    fn recontar(&mut self) {
        let mut c = [0u32; 6];
        for e in &self.ents {
            c[(e.tipo as usize).min(5)] += 1;
        }
        self.cont = c;
        let v = ((c[3] as f32) + (c[4] as f32) * 2.0 + (c[5] as f32) * 0.3) / 150.0;
        self.veg = v.clamp(0.0, 1.0);
    }

    fn gerar_espontanea(&mut self, dt: f32) {
        if self.habit < 0.4 || self.anos_hab < self.espera {
            return;
        }
        let media = self.habit * 0.8 * dt;
        let mut n = media.floor() as usize;
        if self.rng.f() < media.fract() {
            n += 1;
        }
        let s = self.nivel_mar();
        for _ in 0..n {
            if self.ents.len() >= self.limite || (self.cont[0] as usize) > self.limite / 3 {
                break;
            }
            for _ in 0..14 {
                let d = self.rng.dir();
                let h = self.altura(d);
                if h < s {
                    let st = stats_base(&mut self.rng);
                    self.ents.push(Entidade {
                        tipo: T_MOLECULA,
                        variante: 0,
                        dir: d,
                        h,
                        energia: 1.0,
                        idade: 0.0,
                        rumo: 0.0,
                        stats: st,
                        forma: 0,
                    });
                    self.cont[0] += 1;
                    break;
                }
            }
        }
    }

    fn mover(&self, e: &mut Entidade, d: f32, s: f32) -> bool {
        let (t1, t2) = base_tang(e.dir);
        let m = add(mul(t1, e.rumo.cos()), mul(t2, e.rumo.sin()));
        let nd = norm(add(e.dir, mul(m, d / RAIO)));
        let h = self.altura(nd);
        if terreno_ok(e.tipo, e.variante, h, s) {
            e.dir = nd;
            e.h = h;
            true
        } else {
            false
        }
    }

    fn buscar<F: Fn(&Entidade) -> bool>(
        &self,
        g: &Grade,
        ents: &[Entidade],
        i: usize,
        e: &Entidade,
        lim: usize,
        alcance: f32,
        ok: F,
    ) -> Option<usize> {
        let (cx, cy, cz) = Grade::cel(e.dir);
        let a = alcance.min(16.0);
        let mut md = a * a;
        let mut melhor: Option<usize> = None;
        let mut vistos = 0usize;
        for dx in -1..=1i32 {
            for dy in -1..=1i32 {
                for dz in -1..=1i32 {
                    let (x, y, z) = (cx + dx, cy + dy, cz + dz);
                    if x < 0 || y < 0 || z < 0 || x > 11 || y > 11 || z > 11 {
                        continue;
                    }
                    if let Some(l) = g.m.get(&(x * 144 + y * 12 + z)) {
                        for &jj in l.iter() {
                            let j = jj as usize;
                            if j == i {
                                continue;
                            }
                            vistos += 1;
                            if vistos > lim {
                                return melhor;
                            }
                            let o = &ents[j];
                            if o.energia <= 0.0 || !ok(o) {
                                continue;
                            }
                            let d = sub(o.dir, e.dir);
                            let dd = dot(d, d) * RAIO * RAIO;
                            if dd < md {
                                md = dd;
                                melhor = Some(j);
                            }
                        }
                    }
                }
            }
        }
        melhor
    }

    fn atualizar(&mut self, dt: f32) {
        let mut ents = std::mem::take(&mut self.ents);
        let n0 = ents.len();
        let s = self.nivel_mar();
        let wf = (self.agua / 0.25).clamp(0.0, 1.0);
        let dens = (1.0 - n0 as f32 / self.limite as f32).clamp(0.02, 1.0);
        let temp = self.temp;
        let habit = self.habit;
        let mutp = self.p.mutacao;
        let off = self.sabor.tc - 18.0;
        let mut grade = Grade::default();
        for (k, e) in ents.iter().enumerate() {
            grade.add(k as u32, e.dir);
        }
        let mut nasc: Vec<Entidade> = Vec::new();

        for i in 0..n0 {
            if ents[i].energia <= 0.0 {
                continue;
            }
            let mut e = ents[i];
            e.idade += dt;
            let st = e.stats;
            let lt = self.temp_local(temp, e.dir[1]) - off;
            let lo = -10.0 - st[S_RFRIO] * 50.0;
            let hi = 35.0 + st[S_RCALOR] * 70.0;
            let stress = if lt > hi {
                (lt - hi) / 30.0
            } else if lt < lo {
                (lo - lt) / 30.0
            } else {
                0.0
            };
            let ok_terr = terreno_ok(e.tipo, e.variante, e.h, s);
            let mut morto = false;
            let mut delta = 0.0f32;

            match e.tipo {
                T_MOLECULA => {
                    if stress > 1.0 || !ok_terr {
                        morto = true;
                    } else if habit > 0.35 && e.idade > 4.0 {
                        let p = habit * 0.04 * (1.0 + mutp) * dt;
                        if self.rng.f() < p {
                            e.tipo = T_CELULA;
                            e.energia = 1.0;
                            e.stats = stats_celula(&mut self.rng);
                        }
                    }
                }
                T_CELULA => {
                    let ganho =
                        (0.18 + st[S_FOTO] * 0.5) * wf * (1.0 + st[S_COMPLEX] * 0.6) * dens;
                    let custo = 0.12
                        + st[S_TAMANHO] * 0.12
                        + st[S_ESTOMAGO] * 0.04
                        + st[S_COMPLEX] * 0.06
                        + stress * 0.8;
                    delta += ganho - custo;
                    if !ok_terr {
                        delta -= 0.6;
                    }
                    let mut achou = false;
                    if e.energia < 2.5 {
                        let alc = 5.0 + st[S_VISAO] * 9.0;
                        let alvo =
                            self.buscar(&grade, &ents, i, &e, 6, alc, |o| o.tipo == T_MOLECULA);
                        if let Some(j) = alvo {
                            achou = true;
                            let ad = ents[j].dir;
                            if dist(ad, e.dir) < 2.5 {
                                ents[j].energia = -1.0;
                                e.energia += 0.6;
                            } else {
                                e.rumo = rumo_para(e.dir, ad);
                            }
                        }
                    }
                    if !achou {
                        e.rumo += self.rng.gauss() * 0.6 * dt.sqrt();
                    }
                    let passo = ((0.8 + st[S_VELOCIDADE] * 3.0) * dt).min(4.0);
                    if !self.mover(&mut e, passo, s) {
                        e.rumo += PI * (0.5 + self.rng.f());
                    }
                }
                T_ANIMAL => {
                    let custo = 0.20
                        + st[S_TAMANHO] * 0.25
                        + st[S_ESTOMAGO] * 0.10
                        + st[S_VELOCIDADE] * 0.15
                        + st[S_INTELIGENCIA] * 0.10
                        + stress * 0.8;
                    delta += 0.05 - custo;
                    if !ok_terr {
                        delta -= 0.6;
                    }
                    let tam = st[S_TAMANHO];
                    let agr = st[S_AGRESS];
                    let mut achou = false;
                    if e.energia < 2.5 {
                        let alc = 5.0 + st[S_VISAO] * 11.0;
                        let lim = 6 + (st[S_INTELIGENCIA] * 30.0) as usize;
                        let alvo = self.buscar(&grade, &ents, i, &e, lim, alc, |o| match o.tipo {
                            T_CELULA | T_PLANTA | T_FUNGO | T_MOLECULA => true,
                            T_ANIMAL => agr > 0.55 && o.stats[S_TAMANHO] < tam,
                            _ => false,
                        });
                        if let Some(j) = alvo {
                            achou = true;
                            let al = ents[j];
                            if dist(al.dir, e.dir) < 2.5 + tam * 2.5 {
                                ents[j].energia = -1.0;
                                e.energia +=
                                    (0.5 + al.energia.max(0.0) * 0.5) * (0.6 + st[S_ESTOMAGO]);
                            } else {
                                e.rumo = rumo_para(e.dir, al.dir);
                            }
                        }
                    }
                    if !achou {
                        e.rumo += self.rng.gauss() * 0.5 * dt.sqrt();
                    }
                    let passo =
                        ((2.0 + st[S_VELOCIDADE] * 14.0) * (0.5 + st[S_FOLEGO]) * dt).min(8.0);
                    if !self.mover(&mut e, passo, s) {
                        e.rumo += PI * (0.5 + self.rng.f());
                    }
                }
                _ => {
                    // planta, árvore, fungo: sem IA
                    let base = if e.tipo == T_FUNGO {
                        0.12 + st[S_DECOMP] * 0.6
                    } else {
                        0.15 + st[S_FOTO] * 0.7
                    };
                    let bonus = if e.tipo == T_ARVORE { 1.3 } else { 1.0 };
                    let ganho = base * bonus * wf * dens;
                    let custo = 0.08 + st[S_TAMANHO] * 0.06 + stress * 0.9;
                    delta += ganho - custo;
                    if !ok_terr {
                        delta -= 0.6;
                    }
                }
            }

            if !morto {
                e.energia += delta * dt;
                if e.energia > 3.0 {
                    e.energia = 3.0;
                }
                let mult = 0.6 + st[S_VIDA] * 0.8;
                let maxid = mult
                    * match e.tipo {
                        T_MOLECULA => 120.0,
                        T_CELULA => 30.0 + st[S_LONG] * 300.0,
                        T_ANIMAL => 40.0 + st[S_LONG] * 400.0,
                        T_ARVORE => 150.0 + st[S_LONG] * 800.0,
                        _ => 60.0 + st[S_LONG] * 400.0,
                    };
                if e.idade > maxid || e.energia <= 0.0 || stress > 3.0 {
                    morto = true;
                }
                if e.tipo == T_ANIMAL
                    && self.rng.f() < st[S_OSSOS] * st[S_VELOCIDADE] * 0.02 * dt
                {
                    morto = true;
                }
            }
            if morto {
                ents[i].energia = -1.0;
                continue;
            }

            // reprodução
            if e.tipo != T_MOLECULA
                && e.energia > 2.0
                && ents.len() + nasc.len() < self.limite
            {
                let pr = ((0.25 + st[S_FERT] * 0.75) * dt).min(1.0);
                if self.rng.f() < pr {
                    e.energia *= 0.5;
                    let mut f = e;
                    f.idade = 0.0;
                    f.rumo = self.rng.f() * 2.0 * PI;
                    let r = if e.tipo == T_ANIMAL || e.tipo == T_CELULA {
                        1.5 + self.rng.f() * 3.0
                    } else {
                        2.0 + self.rng.f() * 6.0
                    };
                    if self.mover(&mut f, r, s) {
                        if self.rng.f() < 0.15 + mutp * 0.7 {
                            mutar(&mut f, &mut self.rng, 0.4 + mutp * 1.2);
                            promover(&mut f, s, &mut self.rng);
                            // animal evolui para outro animal: muda de plano corporal ou de locomoção
                            if f.tipo == T_ANIMAL && self.rng.f() < 0.10 + mutp * 0.3 {
                                let u1 = self.rng.f();
                                let u2 = self.rng.f();
                                let nf = catalogo::forma_vizinha(f.forma, u1, u2);
                                let nada = catalogo::item(nf).tag == 0;
                                let nv: u8 = if nada {
                                    1
                                } else if f.variante == 1 {
                                    0
                                } else {
                                    f.variante
                                };
                                if terreno_ok(T_ANIMAL, nv, f.h, s) {
                                    f.forma = nf;
                                    f.variante = nv;
                                }
                            }
                            if (f.tipo == T_PLANTA || f.tipo == T_ARVORE) && self.rng.f() < 0.10 {
                                f.forma = catalogo::forma_planta(self.rng.f());
                            }
                            coerente(&mut f, &mut self.rng);
                        }
                        nasc.push(f);
                    } else {
                        e.energia *= 2.0;
                    }
                }
            }
            ents[i] = e;
        }

        ents.retain(|e| e.energia > 0.0);
        for f in nasc {
            if ents.len() < self.limite {
                ents.push(f);
            }
        }
        self.ents = ents;
        self.recontar();
    }

    // ----- ações do jogador -----
    /// 0 = ok, 1 = limite de população, 2 = local inválido
    pub fn semear(&mut self, d: V3, tipo_ui: i32) -> i32 {
        if self.ents.len() >= self.limite {
            return 1;
        }
        let d = norm(d);
        let h = self.altura(d);
        let s = self.nivel_mar();
        let (tipo, var) = match tipo_ui {
            0 => (T_MOLECULA, 0u8),
            1 => (T_CELULA, 0u8),
            2 => (T_ANIMAL, if h < s { 1u8 } else { 0u8 }),
            3 => (T_PLANTA, 0u8),
            4 => (T_ARVORE, 0u8),
            5 => (T_FUNGO, 0u8),
            _ => (T_ANIMAL, 2u8),
        };
        if !terreno_ok(tipo, var, h, s) {
            return 2;
        }
        let mut st = stats_base(&mut self.rng);
        match tipo {
            T_CELULA => {
                st[S_FOTO] = self.rng.range(0.2, 0.5);
            }
            T_ANIMAL => {
                st[S_VELOCIDADE] = self.rng.range(0.3, 0.6);
                st[S_VISAO] = self.rng.range(0.4, 0.7);
                st[S_INTELIGENCIA] = self.rng.range(0.25, 0.5);
                st[S_FOLEGO] = self.rng.range(0.4, 0.6);
                st[S_ESTOMAGO] = self.rng.range(0.3, 0.5);
                st[S_TAMANHO] = self.rng.range(0.3, 0.5);
            }
            T_PLANTA | T_ARVORE => {
                st[S_FOTO] = self.rng.range(0.5, 0.8);
                if tipo == T_ARVORE {
                    st[S_TAMANHO] = self.rng.range(0.7, 0.95);
                }
            }
            T_FUNGO => {
                st[S_DECOMP] = self.rng.range(0.5, 0.8);
            }
            _ => {}
        }
        let forma = match tipo {
            T_ANIMAL => catalogo::forma_animal(self.rng.f(), var),
            T_PLANTA | T_ARVORE => catalogo::forma_planta(self.rng.f()),
            _ => 0,
        };
        let rumo = self.rng.f() * 2.0 * PI;
        self.ents.push(Entidade {
            tipo,
            variante: var,
            dir: d,
            h,
            energia: 1.2,
            idade: 0.0,
            rumo,
            stats: st,
            forma,
        });
        self.recontar();
        0
    }

    // ----- render das entidades (buffer de MultiMesh: 12 transform + 4 cor) -----
    // moléculas e células só existem no mundo microscópico: aqui ficam invisíveis (escala zero)
    pub fn render_buffer(&self) -> (Vec<f32>, usize) {
        let mut buf = vec![0f32; CAP * 16];
        let s = self.nivel_mar();
        let n = self.ents.len().min(CAP);
        for (k, e) in self.ents.iter().take(n).enumerate() {
            if e.tipo == T_MOLECULA || e.tipo == T_CELULA {
                continue;
            }
            let (col, sz, hf) = visual(e, &self.sabor);
            let up = e.dir;
            let rf = if up[1].abs() < 0.95 {
                [0.0, 1.0, 0.0]
            } else {
                [1.0, 0.0, 0.0]
            };
            let right = norm(cross(rf, up));
            let fwd = cross(right, up);
            let x = mul(right, sz);
            let y = mul(up, sz * hf);
            let z = mul(fwd, sz);
            let p = mul(up, RAIO + e.h.max(s) * AMP + sz * hf * 0.5);
            let o = k * 16;
            buf[o] = x[0];
            buf[o + 1] = y[0];
            buf[o + 2] = z[0];
            buf[o + 3] = p[0];
            buf[o + 4] = x[1];
            buf[o + 5] = y[1];
            buf[o + 6] = z[1];
            buf[o + 7] = p[1];
            buf[o + 8] = x[2];
            buf[o + 9] = y[2];
            buf[o + 10] = z[2];
            buf[o + 11] = p[2];
            buf[o + 12] = col[0];
            buf[o + 13] = col[1];
            buf[o + 14] = col[2];
            buf[o + 15] = 1.0;
        }
        (buf, n)
    }

    // ----- salvar / carregar -----
    pub fn exportar(&self) -> Vec<f32> {
        let mut v = vec![
            1.0,
            self.p.inclinacao,
            self.p.lua,
            self.p.nucleo,
            self.p.reflexao,
            self.p.chuva,
            self.p.mutacao,
            self.idade as f32,
            self.temp,
            self.agua,
            self.veg,
            self.ents.len() as f32,
        ];
        for e in &self.ents {
            v.push(e.tipo as f32);
            v.push(e.variante as f32);
            v.extend_from_slice(&e.dir);
            v.push(e.h);
            v.push(e.energia);
            v.push(e.idade);
            v.push(e.rumo);
            v.extend_from_slice(&e.stats);
        }
        v.push(self.anos_hab as f32);
        // formas (catálogo) ficam no fim para não quebrar saves antigos
        for e in &self.ents {
            v.push(e.forma as f32);
        }
        v
    }

    pub fn importar(&mut self, seed: i64, d: &[f32]) -> bool {
        let por = 9 + N_STATS;
        if d.len() < 12 || d[0] != 1.0 {
            return false;
        }
        let n = d[11] as usize;
        if d.len() < 12 + n * por {
            return false;
        }
        let mut m = Mundo::novo(seed);
        m.p = Params {
            inclinacao: d[1],
            lua: d[2],
            nucleo: d[3],
            reflexao: d[4],
            chuva: d[5],
            mutacao: d[6],
        };
        m.idade = d[7] as f64;
        m.temp = d[8];
        m.agua = d[9];
        let fim = 12 + n * por;
        let tem_formas = d.len() >= fim + 1 + n;
        for k in 0..n {
            let o = 12 + k * por;
            let mut e = Entidade {
                tipo: d[o] as u8,
                variante: d[o + 1] as u8,
                dir: [d[o + 2], d[o + 3], d[o + 4]],
                h: d[o + 5],
                energia: d[o + 6],
                idade: d[o + 7],
                rumo: d[o + 8],
                stats: [0.0; N_STATS],
                forma: if tem_formas { d[fim + 1 + k] as u16 } else { 0 },
            };
            for q in 0..N_STATS {
                e.stats[q] = d[o + 9 + q];
            }
            if e.tipo > 5 {
                continue;
            }
            m.ents.push(e);
        }
        if d.len() > fim {
            m.anos_hab = d[fim] as f64;
        } else {
            m.anos_hab = m.espera;
        }
        // saves antigos (ou formas inválidas): sorteia uma forma compatível
        for e in m.ents.iter_mut() {
            let cat = catalogo::item(e.forma).cat;
            if e.tipo == T_ANIMAL && cat != C_ANIMAL {
                e.forma = catalogo::forma_animal(m.rng.f(), e.variante);
            } else if (e.tipo == T_PLANTA || e.tipo == T_ARVORE) && cat != C_PLANTA {
                e.forma = catalogo::forma_planta(m.rng.f());
            }
        }
        m.limite = self.limite;
        m.recontar();
        m.versao = self.versao.wrapping_add(1);
        *self = m;
        true
    }

    pub fn status(&self) -> String {
        let ev = if self.evento.is_empty() {
            "nenhum ainda"
        } else {
            self.evento.as_str()
        };
        format!(
            "Seed {} | Idade {}\nTemp {:.0} C | {} {:.0}% | Habitabilidade {:.0}%\nMol {}  Cel {}  Ani {}  Pla {}  Arv {}  Fun {}\nPigmento: {} | Rochas: {}, {}\nÚltimo evento: {}",
            self.seed,
            fmt_anos(self.idade),
            self.temp,
            self.sabor.liq_nome,
            self.agua * 100.0,
            self.habit * 100.0,
            self.cont[0],
            self.cont[1],
            self.cont[2],
            self.cont[3],
            self.cont[4],
            self.cont[5],
            self.sabor.pig_nome,
            self.sabor.rocha_nome[0],
            self.sabor.rocha_nome[1],
            ev
        )
    }
}

/// (cor, tamanho, fator de altura)
fn visual(e: &Entidade, sab: &Sabor) -> (V3, f32, f32) {
    let st = &e.stats;
    let tam = st[S_TAMANHO];
    let tint = (st[S_INTELIGENCIA] - 0.3) * 0.25;
    let g = (e.idade / 15.0).min(1.0) * 0.6 + 0.4;
    let it = catalogo::item(e.forma);
    let c01 = |c: V3| -> V3 {
        [
            (c[0] + tint).clamp(0.0, 1.0),
            (c[1] + tint).clamp(0.0, 1.0),
            (c[2] + tint).clamp(0.0, 1.0),
        ]
    };
    match e.tipo {
        T_MOLECULA => ([0.55, 0.95, 0.35], 0.9, 1.0),
        T_CELULA => ([0.92, 0.6, 0.3], 1.3, 1.0),
        T_ANIMAL => {
            let (fa, fb, base) = if it.cat == C_ANIMAL {
                (it.a, it.b, it.cor)
            } else {
                (1.0, 1.0, [0.95, 0.78, 0.25])
            };
            (c01(base), (1.8 + tam * 2.2) * fa, fb.max(0.3))
        }
        T_PLANTA => {
            let (fa, fb, lc) = if it.cat == C_PLANTA { (it.a, it.b, it.c) } else { (1.0, 1.0, 1.0) };
            let pc = mul(sab.pig_cor, lc);
            (c01(pc), (1.2 + tam * 1.5) * g * fa, 1.3 * fb)
        }
        T_ARVORE => {
            let (fa, fb, lc) = if it.cat == C_PLANTA { (it.a, it.b, it.c) } else { (1.0, 1.0, 1.0) };
            let pc = mul(sab.pig_cor, lc * 0.7);
            (c01(pc), (2.2 + tam * 1.5) * g * fa, 2.2 * fb)
        }
        _ => {
            let pc = sab.pig_cor;
            let inv = [1.0 - pc[0] * 0.6, 1.0 - pc[1] * 0.6, 1.0 - pc[2] * 0.6];
            (mix(inv, [0.9, 0.9, 0.9], 0.4), 1.4 * g, 0.8)
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn deterministico() {
        let a = Mundo::novo(42);
        let b = Mundo::novo(42);
        let d = norm([0.3, 0.5, 0.8]);
        assert_eq!(a.altura(d), b.altura(d));
        assert_eq!(a.p.nucleo, b.p.nucleo);
        assert_eq!(a.sabor.liq_nome, b.sabor.liq_nome);
    }

    #[test]
    fn chunk_valido() {
        let mut m = Mundo::novo(1);
        m.gerar_chunk(2, 3, 4);
        assert_eq!(m.cv.len(), V * V);
        assert_eq!(m.ci.len(), (V - 1) * (V - 1) * 6);
        assert!(m.cv.iter().all(|p| p.iter().all(|x| x.is_finite())));
    }

    #[test]
    fn geologia_aleatoria_e_limitada() {
        let mut m = Mundo::novo(11);
        assert!(m.temp > 1000.0 && m.agua == 0.0);
        for _ in 0..80 {
            m.avancar(20.0e6);
        }
        assert!(m.temp.is_finite() && m.agua >= 0.0 && m.agua <= 1.0);
        assert!(m.idade > 1.5e9);
    }

    #[test]
    fn planetas_diferentes_entre_si() {
        let mut liq = std::collections::HashSet::new();
        let mut secos = 0;
        for s in 0..60 {
            let m = Mundo::novo(s);
            liq.insert(m.sabor.liquido);
            if m.sabor.amax < 0.1 {
                secos += 1;
            }
        }
        assert!(liq.len() >= 4, "liquidos={}", liq.len());
        assert!(secos >= 1, "nenhum planeta seco em 60");
    }

    #[test]
    fn evento_aplica_efeito() {
        let mut m = Mundo::novo(5);
        m.temp = 20.0;
        m.agua = 0.5;
        for _ in 0..40 {
            m.evento_aleatorio();
        }
        assert!(!m.evento.is_empty());
        assert!(m.temp.is_finite() && m.agua >= 0.0 && m.agua <= 1.0);
    }

    #[test]
    fn simulacao_estavel() {
        let mut m = Mundo::novo(7);
        m.sabor = Sabor::padrao();
        m.sabor.amax = 0.8;
        m.p.reflexao = 0.3;
        m.p.nucleo = 4000.0;
        m.p.chuva = 0.6;
        m.p.lua = 1.0;
        m.p.inclinacao = 23.0;
        m.temp = 20.0;
        m.agua = 0.5;
        m.anos_hab = m.espera;
        for _ in 0..600 {
            m.avancar(1.0);
        }
        assert!(m.temp.is_finite() && m.agua >= 0.0 && m.agua <= 1.0);
        assert!(m.habit > 0.3, "habit={} temp={} agua={}", m.habit, m.temp, m.agua);
        let mut r = Rng::new(5);
        for _ in 0..300 {
            let d = r.dir();
            m.semear(d, 1);
        }
        for _ in 0..2000 {
            m.avancar(1.0);
        }
        assert!(m.ents.len() <= m.limite);
        assert!(m.ents.iter().all(|e| e.energia.is_finite() && e.dir[0].is_finite()));
        let d = m.exportar();
        let mut m2 = Mundo::novo(7);
        assert!(m2.importar(7, &d));
        assert_eq!(m2.ents.len(), m.ents.len());
        let (buf, n) = m.render_buffer();
        assert_eq!(buf.len(), CAP * 16);
        assert_eq!(n, m.ents.len().min(CAP));
    }

    #[test]
    fn animais_evoluem_de_forma() {
        let mut m = Mundo::novo(9);
        m.sabor = Sabor::padrao();
        let mut r = Rng::new(3);
        let mut e = Entidade {
            tipo: T_ANIMAL,
            variante: 1,
            dir: [0.0, 1.0, 0.0],
            h: -0.5,
            energia: 1.0,
            idade: 0.0,
            rumo: 0.0,
            stats: stats_base(&mut r),
            forma: catalogo::forma_animal(0.4, 1),
        };
        coerente(&mut e, &mut r);
        assert_eq!(catalogo::item(e.forma).tag, 0);
        let f0 = e.forma;
        let nf = catalogo::forma_vizinha(f0, 0.9, 0.7);
        assert_ne!(nf, f0);
    }
}
