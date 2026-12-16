//! Mundo microscópico 2D: moléculas, células com interior, mutação a cada divisão e IA leve.
//! Toda a lógica fica aqui (Rust). O Godot só desenha os buffers prontos.
use godot::prelude::*;

pub const NT: usize = 5; // tipos de molécula (cores)
pub const NG: usize = 24; // genes (lista de status)
pub const LARG: f32 = 2400.0;
pub const ALT: f32 = 1500.0;
pub const MAX_MOL: usize = 3200;
pub const MAX_CEL: usize = 420;
pub const R_BASE: f32 = 30.0;
pub const R_MOL: f32 = 3.2;
const GRADE: f32 = 80.0;
const GW: usize = 30;
const GH: usize = 19;
const DPI: f32 = std::f32::consts::TAU;
const MPI: f32 = std::f32::consts::PI;
// cota do estoque da célula por cor (rosa, amarela, azul, branca, verde)
const SHARE: [f32; NT] = [0.34, 0.30, 0.16, 0.06, 0.14];

pub const G_VIDA: usize = 0;
pub const G_FOLEGO: usize = 1;
pub const G_ESTOMAGO: usize = 2;
pub const G_INTEL: usize = 3;
pub const G_VEL: usize = 4;
pub const G_TAM: usize = 5;
pub const G_METAB: usize = 6;
pub const G_EFIC: usize = 7;
pub const G_FOTO: usize = 8;
pub const G_FRAG: usize = 9;
pub const G_AGRES: usize = 10;
pub const G_SOCIAL: usize = 11;
pub const G_VISAO: usize = 12;
pub const G_FERT: usize = 13;
pub const G_LONGEV: usize = 14;
pub const G_AFIN0: usize = 15; // 15..=19: afinidade por cada cor de molécula
pub const G_TEMP: usize = 20;
pub const G_CURIO: usize = 21;
pub const G_MEDO: usize = 22;
pub const G_REGEN: usize = 23;

pub const NOMES_GENES: [&str; NG] = [
    "Vida", "Fôlego", "Estômago", "Inteligência", "Velocidade", "Tamanho", "Metabolismo",
    "Eficiência", "Fotossíntese", "Fragilidade da membrana", "Agressividade", "Sociabilidade",
    "Visão", "Fertilidade", "Longevidade", "Afin. rosa", "Afin. amarela", "Afin. azul",
    "Afin. branca", "Afin. verde", "Tol. térmica", "Curiosidade", "Medo", "Regeneração",
];
// segunda lista: o tipo de erro de cópia
pub const NOMES_MUT: [&str; 6] = ["pontual", "deslocamento", "inversão", "duplicação", "deleção", "silenciosa"];
pub const NOMES_COR: [&str; NT] = ["rosa", "amarela", "azul", "branca", "verde"];
pub const PALETA: [[f32; 3]; NT] = [
    [1.0, 0.6, 0.65],
    [0.95, 0.8, 0.3],
    [0.55, 0.65, 0.8],
    [1.0, 1.0, 1.0],
    [0.7, 0.82, 0.4],
];

pub struct Rng(u64);
impl Rng {
    pub fn novo(s: u64) -> Self {
        Rng((s ^ 0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn f(&mut self) -> f32 {
        ((self.u64() >> 40) as f32) / 16777216.0
    }
    pub fn r(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn n(&mut self) -> f32 {
        (self.f() + self.f() + self.f() + self.f() - 2.0) * 1.732
    }
    pub fn i(&mut self, n: usize) -> usize {
        (self.u64() % (n as u64)) as usize
    }
}

fn hash01(a: u32, b: u32, c: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA6B) ^ c.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    ((h >> 8) as f32) / 16777216.0
}

#[derive(Clone, Copy)]
pub struct Mol {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub t: u8,
    pub ativa: bool,
}

pub struct Vent {
    pub x: f32,
    pub y: f32,
    pub t: u8,
    pub taxa: f32,
    pub acum: f32,
}

#[derive(Clone)]
pub struct Cel {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub ang: f32,
    pub g: [f32; NG],
    pub inv: [f32; NT],
    pub energia: f32,
    pub vida: f32,
    pub m: f32,
    pub idade: f32,
    pub div: f32,
    pub geracao: u32,
    pub n_mut: u32,
    pub estado: u8,
    pub viva: bool,
    pub tem_alvo: bool,
    pub alvo_x: f32,
    pub alvo_y: f32,
    pub tem_mem: bool,
    pub mem_x: f32,
    pub mem_y: f32,
    pub pensar: f32,
    pub acum_ex: f32,
    pub ult_gene: u8,
    pub ult_tipo: u8,
    pub ult_antes: f32,
    pub ult_depois: f32,
}

impl Cel {
    pub fn nova(id: u32, x: f32, y: f32, g: [f32; NG], ang: f32) -> Cel {
        let mut c = Cel {
            id,
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            ang,
            g,
            inv: [0.0; NT],
            energia: 0.0,
            vida: 0.0,
            m: 1.0,
            idade: 0.0,
            div: 0.0,
            geracao: 0,
            n_mut: 0,
            estado: 0,
            viva: true,
            tem_alvo: false,
            alvo_x: 0.0,
            alvo_y: 0.0,
            tem_mem: false,
            mem_x: 0.0,
            mem_y: 0.0,
            pensar: 0.0,
            acum_ex: 0.0,
            ult_gene: 0,
            ult_tipo: 5,
            ult_antes: 0.0,
            ult_depois: 0.0,
        };
        c.vida = c.vida_max();
        c
    }
    pub fn raio(&self) -> f32 {
        R_BASE * self.g[G_TAM].clamp(0.45, 2.8) * (0.7 + 0.3 * self.m)
    }
    pub fn cap_energia(&self) -> f32 {
        30.0 * (0.7 + 0.3 * self.g[G_ESTOMAGO])
    }
    pub fn cap_inv(&self) -> f32 {
        14.0 * self.g[G_ESTOMAGO] * self.m.max(0.6)
    }
    pub fn vida_max(&self) -> f32 {
        10.0 * self.g[G_VIDA]
    }
    pub fn total(&self) -> f32 {
        self.inv.iter().sum()
    }
    /// a cor da célula vem do que ela tem dentro: molécula rosa deixa rosa, amarela deixa amarela...
    pub fn cor(&self) -> [f32; 3] {
        let pal = [0.80f32, 0.86, 0.84];
        let tot = self.total();
        if tot < 0.05 {
            return pal;
        }
        let mut c = [0.0f32; 3];
        for t in 0..NT {
            let w = self.inv[t] / tot;
            for k in 0..3 {
                c[k] += w * PALETA[t][k];
            }
        }
        let cheio = (tot / (self.cap_inv() * 0.45)).clamp(0.0, 1.0);
        let q = 0.4 + 0.6 * cheio;
        [
            pal[0] + (c[0] - pal[0]) * q,
            pal[1] + (c[1] - pal[1]) * q,
            pal[2] + (c[2] - pal[2]) * q,
        ]
    }
}

pub fn limiar(g: &[f32; NG]) -> f32 {
    (2.0 - 0.4 * (g[G_FERT] - 1.0)).clamp(1.3, 3.0)
}

pub fn distancia_genes(a: &[f32; NG], b: &[f32; NG]) -> f32 {
    let mut s = 0.0f32;
    for i in 0..NG {
        s += (a[i] - b[i]).abs();
    }
    s / NG as f32
}

fn limites(g: &mut [f32; NG]) {
    for i in 0..NG {
        g[i] = g[i].clamp(0.0, 4.0);
    }
    g[G_TAM] = g[G_TAM].clamp(0.45, 2.8);
    g[G_VISAO] = g[G_VISAO].max(0.25);
    g[G_VIDA] = g[G_VIDA].max(0.3);
    g[G_METAB] = g[G_METAB].max(0.2);
    g[G_EFIC] = g[G_EFIC].max(0.3);
    g[G_ESTOMAGO] = g[G_ESTOMAGO].max(0.3);
    g[G_LONGEV] = g[G_LONGEV].max(0.3);
    g[G_FERT] = g[G_FERT].clamp(0.3, 3.0);
    g[G_VEL] = g[G_VEL].min(3.0);
}

/// Mutação: lista 1 = os genes (status); lista 2 = o tipo de erro de cópia.
/// Devolve (gene, tipo do erro, valor antes, valor depois) do erro principal.
pub fn mutar(g: &mut [f32; NG], rng: &mut Rng, forca: f32) -> (usize, u8, f32, f32) {
    let mut n = 1;
    if rng.f() < forca * 0.5 {
        n += 1;
    }
    if rng.f() < forca * 0.25 {
        n += 1;
    }
    let mut res = (0usize, 5u8, 0.0f32, 0.0f32);
    for k in 0..n {
        let i = rng.i(NG);
        let antes = g[i];
        let sorte = rng.f();
        let tipo: u8 = if sorte < 0.45 {
            0
        } else if sorte < 0.62 {
            1
        } else if sorte < 0.74 {
            2
        } else if sorte < 0.86 {
            3
        } else if sorte < 0.96 {
            4
        } else {
            5
        };
        match tipo {
            0 => {
                g[i] = antes * (1.0 + rng.n() * 0.06 * forca) + rng.n() * 0.01 * forca;
            }
            1 => {
                g[i] = antes * (1.0 + rng.n() * 0.35 * forca) + rng.n() * 0.05 * forca;
            }
            2 => {
                // agressividade não troca de valor de uma vez (predador não nasce do nada)
                let mut j = rng.i(NG);
                if j == G_AGRES || i == G_AGRES {
                    j = i;
                }
                g.swap(i, j);
            }
            3 => {
                let mut j = rng.i(NG);
                if j == G_AGRES || i == G_AGRES {
                    j = i;
                }
                g[i] = (antes + g[j]) * 0.5 + rng.n() * 0.02;
            }
            4 => {
                g[i] = antes * rng.r(0.0, 0.4);
            }
            _ => {}
        }
        if k == 0 {
            res = (i, tipo, antes, g[i]);
        }
    }
    limites(g);
    res.3 = g[res.0];
    res
}

fn genes_base(rng: &mut Rng) -> [f32; NG] {
    let mut g = [1.0f32; NG];
    for i in 0..NG {
        g[i] = (1.0 + rng.n() * 0.12).clamp(0.4, 1.8);
    }
    g[G_FOTO] = 0.02 + rng.f() * 0.1;
    g[G_AGRES] = rng.f() * 0.12;
    g[G_SOCIAL] = rng.r(0.3, 1.0);
    g[G_MEDO] = rng.r(0.3, 0.9);
    g[G_CURIO] = rng.r(0.5, 1.2);
    g[G_INTEL] = rng.r(0.5, 0.9);
    for k in 0..NT {
        g[G_AFIN0 + k] = rng.r(0.5, 1.1);
    }
    g[G_AFIN0 + 3] = rng.r(0.0, 0.2);
    limites(&mut g);
    g
}

fn gi(x: f32) -> usize {
    ((x / GRADE) as usize).min(GW - 1)
}
fn gj(y: f32) -> usize {
    ((y / GRADE) as usize).min(GH - 1)
}
fn faixa(x: f32, y: f32, rad: f32) -> (usize, usize, usize, usize) {
    (
        gi((x - rad).max(0.0)),
        gi((x + rad).max(0.0)),
        gj((y - rad).max(0.0)),
        gj((y + rad).max(0.0)),
    )
}

pub fn corrente(x: f32, y: f32, t: f32) -> (f32, f32) {
    let a = (y * 0.0042 + t * 0.07).sin() + 0.5 * (x * 0.0071 - t * 0.05).cos();
    let b = (x * 0.0039 - t * 0.06).sin() + 0.5 * (y * 0.0063 + t * 0.04).cos();
    (a * 7.0, b * 7.0)
}

fn mol_em(rng: &mut Rng, x: f32, y: f32, raio: f32, t: usize) -> Mol {
    let a = rng.f() * DPI;
    let d = raio * rng.f().sqrt();
    Mol {
        x: (x + a.cos() * d).clamp(2.0, LARG - 2.0),
        y: (y + a.sin() * d).clamp(2.0, ALT - 2.0),
        vx: a.cos() * 15.0,
        vy: a.sin() * 15.0,
        t: t as u8,
        ativa: true,
    }
}

fn derramar(nuvo: &mut Vec<Mol>, rng: &mut Rng, x: f32, y: f32, inv: &[f32; NT], raio: f32, corpo: usize) {
    for t in 0..NT {
        let n = inv[t].round() as usize;
        for _ in 0..n.min(30) {
            nuvo.push(mol_em(rng, x, y, raio, t));
        }
    }
    for _ in 0..corpo.min(20) {
        nuvo.push(mol_em(rng, x, y, raio, 0));
    }
}

pub struct MicroMundo {
    pub seed: u64,
    rng: Rng,
    pub t: f32,
    pub mol: Vec<Mol>,
    pub cel: Vec<Cel>,
    pub vents: Vec<Vent>,
    pub amb: [f32; NT],
    pub fundador: [f32; NG],
    gm: Vec<Vec<u32>>,
    gc: Vec<Vec<u32>>,
    prox_id: u32,
    pub temp: f32,
    pub mutacao: f32,
    acum_amb: f32,
    pub nasc: u32,
    pub mortes: u32,
}

impl Default for MicroMundo {
    fn default() -> Self {
        MicroMundo::novo(1)
    }
}

impl MicroMundo {
    pub fn novo(seed: u64) -> MicroMundo {
        let mut rng = Rng::novo(seed);
        let mut amb = [0.0f32; NT];
        for t in 0..NT {
            amb[t] = 0.3 + rng.f();
        }
        amb[3] *= 0.4;
        let s: f32 = amb.iter().sum();
        for t in 0..NT {
            amb[t] /= s;
        }
        let mut vents = Vec::new();
        let nv = 3 + rng.i(3);
        for _ in 0..nv {
            let opcoes = [0usize, 1, 2, 4];
            let t = opcoes[rng.i(4)];
            vents.push(Vent {
                x: rng.r(200.0, LARG - 200.0),
                y: rng.r(200.0, ALT - 200.0),
                t: t as u8,
                taxa: rng.r(3.0, 7.0),
                acum: 0.0,
            });
        }
        let fundador = genes_base(&mut rng);
        let mut w = MicroMundo {
            seed,
            rng,
            t: 0.0,
            mol: Vec::with_capacity(MAX_MOL + 600),
            cel: Vec::with_capacity(MAX_CEL),
            vents,
            amb,
            fundador,
            gm: vec![Vec::new(); GW * GH],
            gc: vec![Vec::new(); GW * GH],
            prox_id: 1,
            temp: 22.0,
            mutacao: 0.2,
            acum_amb: 0.0,
            nasc: 0,
            mortes: 0,
        };
        for _ in 0..1300 {
            let x = w.rng.r(0.0, LARG);
            let y = w.rng.r(0.0, ALT);
            let t = w.tipo_amb();
            w.mol.push(Mol { x, y, vx: 0.0, vy: 0.0, t: t as u8, ativa: true });
        }
        w
    }

    fn tipo_amb(&mut self) -> usize {
        let mut r = self.rng.f();
        for t in 0..NT {
            if r < self.amb[t] {
                return t;
            }
            r -= self.amb[t];
        }
        NT - 1
    }

    pub fn avancar(&mut self, total: f32) {
        if total <= 0.0 {
            return;
        }
        let n = ((total / 0.1).ceil() as usize).clamp(1, 12);
        let dt = total / n as f32;
        for _ in 0..n {
            self.passo(dt);
        }
    }

    fn passo(&mut self, dt: f32) {
        self.t += dt;
        self.mol.retain(|m| m.ativa);
        self.cel.retain(|c| c.viva);
        self.montar_grades();
        self.mover_moleculas(dt);
        self.emitir(dt);
        let mut nuvo: Vec<Mol> = Vec::new();
        let mut filhos: Vec<Cel> = Vec::new();
        let n = self.cel.len();
        for i in 0..n {
            self.passo_celula(i, dt, &mut nuvo, &mut filhos);
        }
        for m in nuvo {
            if self.mol.len() < MAX_MOL + 500 {
                self.mol.push(m);
            }
        }
        for f in filhos {
            if self.cel.len() < MAX_CEL {
                self.cel.push(f);
            }
        }
    }

    fn montar_grades(&mut self) {
        for b in self.gm.iter_mut() {
            b.clear();
        }
        for b in self.gc.iter_mut() {
            b.clear();
        }
        for (k, m) in self.mol.iter().enumerate() {
            if m.ativa {
                let b = gj(m.y) * GW + gi(m.x);
                self.gm[b].push(k as u32);
            }
        }
        for (k, c) in self.cel.iter().enumerate() {
            if c.viva {
                let b = gj(c.y) * GW + gi(c.x);
                self.gc[b].push(k as u32);
            }
        }
    }

    fn mover_moleculas(&mut self, dt: f32) {
        let t = self.t;
        let rt = dt.sqrt();
        for m in self.mol.iter_mut() {
            if !m.ativa {
                continue;
            }
            let (fx, fy) = corrente(m.x, m.y, t);
            m.vx += self.rng.n() * 18.0 * rt;
            m.vy += self.rng.n() * 18.0 * rt;
            let k = (1.5 * dt).min(0.9);
            m.vx -= m.vx * k;
            m.vy -= m.vy * k;
            m.x += (m.vx + fx) * dt;
            m.y += (m.vy + fy) * dt;
            if m.x < 1.0 {
                m.x = 1.0;
                m.vx = m.vx.abs();
            } else if m.x > LARG - 1.0 {
                m.x = LARG - 1.0;
                m.vx = -m.vx.abs();
            }
            if m.y < 1.0 {
                m.y = 1.0;
                m.vy = m.vy.abs();
            } else if m.y > ALT - 1.0 {
                m.y = ALT - 1.0;
                m.vy = -m.vy.abs();
            }
            if self.rng.f() < dt * 0.004 {
                m.ativa = false;
            }
        }
    }

    fn emitir(&mut self, dt: f32) {
        // ambiente: a água reabastece moléculas aos poucos
        let falta = (2000.0 - self.mol.len() as f32).max(0.0);
        self.acum_amb += falta * 0.01 * dt;
        while self.acum_amb >= 1.0 {
            self.acum_amb -= 1.0;
            let x = self.rng.r(0.0, LARG);
            let y = self.rng.r(0.0, ALT);
            let t = self.tipo_amb();
            if self.mol.len() < MAX_MOL {
                self.mol.push(Mol { x, y, vx: 0.0, vy: 0.0, t: t as u8, ativa: true });
            }
        }
        // fontes hidrotermais: jorram sempre o mesmo tipo
        for v in self.vents.iter_mut() {
            v.acum += v.taxa * dt;
            while v.acum >= 1.0 {
                v.acum -= 1.0;
                if self.mol.len() < MAX_MOL {
                    let m = mol_em(&mut self.rng, v.x, v.y, 40.0, v.t as usize);
                    self.mol.push(m);
                }
            }
        }
    }

    /// Pensamento da célula (IA leve, tipo WorldBox): só roda de tempos em tempos.
    fn pensar(&mut self, i: usize, c: &mut Cel) {
        let g = c.g;
        let intel = g[G_INTEL];
        c.pensar = (0.35 + self.rng.f() * 0.35) / (0.6 + 0.4 * intel.min(2.5));
        let raio = c.raio();
        let alc = 90.0 * g[G_VISAO] * (0.6 + 0.4 * intel.min(2.5));
        let cap_e = c.cap_energia();
        let fome = (1.0 - c.energia / cap_e).clamp(0.0, 1.0);

        let mut perigo: Option<(f32, f32, f32)> = None;
        let mut presa: Option<(f32, f32, f32)> = None;
        let mut parente: Option<(f32, f32, f32)> = None;
        let (x0, x1, y0, y1) = faixa(c.x, c.y, alc);
        for yy in y0..=y1 {
            for xx in x0..=x1 {
                let b = yy * GW + xx;
                for &k in self.gc[b].iter() {
                    let k = k as usize;
                    if k == i {
                        continue;
                    }
                    let o = &self.cel[k];
                    if !o.viva {
                        continue;
                    }
                    let dx = o.x - c.x;
                    let dy = o.y - c.y;
                    let d2 = dx * dx + dy * dy;
                    if d2 > alc * alc {
                        continue;
                    }
                    let ro = o.raio();
                    if distancia_genes(&c.g, &o.g) < 0.12 {
                        if parente.map_or(true, |p| d2 < p.0) {
                            parente = Some((d2, o.x, o.y));
                        }
                        continue;
                    }
                    if o.g[G_AGRES] > 0.35 && ro > raio * 1.1 {
                        if perigo.map_or(true, |p| d2 < p.0) {
                            perigo = Some((d2, o.x, o.y));
                        }
                    } else if g[G_AGRES] > 0.35 && ro < raio * 0.95 {
                        if presa.map_or(true, |p| d2 < p.0) {
                            presa = Some((d2, o.x, o.y));
                        }
                    }
                }
            }
        }
        c.estado = 0;
        c.tem_alvo = false;
        let medo = g[G_MEDO] * (0.4 + 0.6 * intel.min(1.5));
        if let Some(p) = perigo {
            if self.rng.f() < 0.3 + medo * 0.6 {
                let dx = c.x - p.1;
                let dy = c.y - p.2;
                let l = (dx * dx + dy * dy).sqrt().max(0.001);
                c.alvo_x = c.x + dx / l * 160.0;
                c.alvo_y = c.y + dy / l * 160.0;
                c.tem_alvo = true;
                c.estado = 2;
                return;
            }
        }
        if g[G_AGRES] > 0.35 && fome > 0.3 {
            if let Some(p) = presa {
                c.alvo_x = p.1;
                c.alvo_y = p.2;
                c.tem_alvo = true;
                c.estado = 3;
                return;
            }
        }
        // o que a célula está precisando agora (por cor de molécula)
        let mut pesos = [0.0f32; NT];
        pesos[1] = fome * 1.2;
        pesos[0] = if c.m < limiar(&g) { 0.8 } else { 0.2 };
        pesos[2] = if c.inv[2] < 2.0 { 0.45 } else { 0.1 };
        pesos[4] = if g[G_FOTO] > 0.15 && c.inv[4] < 3.0 { 0.9 * g[G_FOTO].min(1.5) } else { 0.0 };
        let cap_i = c.cap_inv();
        for t in 0..NT {
            // quem já está com o estoque cheio dessa cor não precisa mais dela
            pesos[t] *= (1.0 - c.inv[t] / (cap_i * SHARE[t])).clamp(0.0, 1.0);
        }
        let mut melhor = 0usize;
        let mut mp = -1.0f32;
        for t in 0..NT {
            let w = pesos[t] * g[G_AFIN0 + t] * (0.7 + 0.6 * self.rng.f());
            if w > mp {
                mp = w;
                melhor = t;
            }
        }
        if mp > 0.02 {
            let mut bd = f32::MAX;
            let mut bx = 0.0f32;
            let mut by = 0.0f32;
            let mut achou = false;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    for &k in self.gm[yy * GW + xx].iter() {
                        let m = &self.mol[k as usize];
                        if !m.ativa || m.t as usize != melhor {
                            continue;
                        }
                        let dx = m.x - c.x;
                        let dy = m.y - c.y;
                        let d2 = dx * dx + dy * dy;
                        if d2 < bd && d2 < alc * alc {
                            bd = d2;
                            bx = m.x;
                            by = m.y;
                            achou = true;
                        }
                    }
                }
            }
            if achou {
                c.alvo_x = bx;
                c.alvo_y = by;
                c.tem_alvo = true;
                c.estado = 1;
                c.mem_x = bx;
                c.mem_y = by;
                c.tem_mem = true;
                return;
            }
            if c.tem_mem && intel > 0.9 && self.rng.f() < 0.5 {
                let dx = c.mem_x - c.x;
                let dy = c.mem_y - c.y;
                if dx * dx + dy * dy < 900.0 {
                    c.tem_mem = false;
                } else {
                    c.alvo_x = c.mem_x;
                    c.alvo_y = c.mem_y;
                    c.tem_alvo = true;
                    c.estado = 1;
                    return;
                }
            }
        }
        if let Some(p) = parente {
            if g[G_SOCIAL] > 1.1 && self.rng.f() < 0.4 {
                c.alvo_x = p.1;
                c.alvo_y = p.2;
                c.tem_alvo = true;
                c.estado = 4;
                return;
            }
        }
        let a = self.rng.f() * DPI;
        let d = 60.0 + self.rng.f() * 120.0 * g[G_CURIO].min(2.0);
        c.alvo_x = c.x + a.cos() * d;
        c.alvo_y = c.y + a.sin() * d;
        c.tem_alvo = true;
        c.estado = 0;
    }

    fn passo_celula(&mut self, i: usize, dt: f32, nuvo: &mut Vec<Mol>, filhos: &mut Vec<Cel>) {
        if !self.cel[i].viva {
            return;
        }
        let mut c = self.cel[i].clone();
        let g = c.g;
        c.idade += dt;
        let raio = c.raio();
        let cap_e = c.cap_energia();
        let cap_inv = c.cap_inv();
        let vmax = c.vida_max();

        c.pensar -= dt;
        if c.pensar <= 0.0 {
            self.pensar(i, &mut c);
        }

        // ---- movimento ----
        let vel_max = 24.0 * g[G_VEL] * if c.energia > 1.0 { 1.0 } else { 0.4 };
        let mut dvx = 0.0f32;
        let mut dvy = 0.0f32;
        if c.tem_alvo {
            let dx = c.alvo_x - c.x;
            let dy = c.alvo_y - c.y;
            let d = (dx * dx + dy * dy).sqrt();
            if d < raio * 0.5 + 4.0 {
                c.tem_alvo = false;
                c.pensar = c.pensar.min(0.05);
            } else {
                let foco = (0.35 + 0.65 * (g[G_INTEL] / 1.5).min(1.0)).min(1.0);
                let vv = vel_max * if c.estado == 2 { 1.5 } else { 1.0 };
                dvx = dx / d * vv * foco;
                dvy = dy / d * vv * foco;
            }
        }
        let ru = 6.0 * (1.3 - 0.4 * g[G_INTEL].min(2.0)).max(0.3);
        dvx += self.rng.n() * ru;
        dvy += self.rng.n() * ru;
        let k = 1.0 - (-2.5 * dt).exp();
        c.vx += (dvx - c.vx) * k;
        c.vy += (dvy - c.vy) * k;
        let (fx, fy) = corrente(c.x, c.y, self.t);
        c.x += (c.vx + fx * 0.5) * dt;
        c.y += (c.vy + fy * 0.5) * dt;
        if c.x < raio {
            c.x = raio;
            c.vx = c.vx.abs();
        } else if c.x > LARG - raio {
            c.x = LARG - raio;
            c.vx = -c.vx.abs();
        }
        if c.y < raio {
            c.y = raio;
            c.vy = c.vy.abs();
        } else if c.y > ALT - raio {
            c.y = ALT - raio;
            c.vy = -c.vy.abs();
        }
        let sp2 = c.vx * c.vx + c.vy * c.vy;
        if sp2 > 4.0 && c.div == 0.0 {
            let a = c.vy.atan2(c.vx);
            let mut da = a - c.ang;
            while da > MPI {
                da -= DPI;
            }
            while da < -MPI {
                da += DPI;
            }
            c.ang += da * (1.0 - (-4.0 * dt).exp());
        }

        // separação entre células
        {
            let (x0, x1, y0, y1) = faixa(c.x, c.y, raio + 60.0);
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    for &kk in self.gc[yy * GW + xx].iter() {
                        let kk = kk as usize;
                        if kk == i {
                            continue;
                        }
                        let o = &self.cel[kk];
                        if !o.viva {
                            continue;
                        }
                        let dx = c.x - o.x;
                        let dy = c.y - o.y;
                        let mn = raio + o.raio() * 0.9;
                        let d2 = dx * dx + dy * dy;
                        if d2 < mn * mn && d2 > 0.0001 {
                            let d = d2.sqrt();
                            let push = (mn - d) * 0.5 * (dt * 8.0).min(1.0);
                            c.x += dx / d * push;
                            c.y += dy / d * push;
                        }
                    }
                }
            }
        }

        // ---- absorver moléculas (afinidade de cada cor + cota do estoque) ----
        let alcance = raio + 8.0;
        if c.total() < cap_inv && c.div == 0.0 {
            let (x0, x1, y0, y1) = faixa(c.x, c.y, alcance);
            'fora: for yy in y0..=y1 {
                for xx in x0..=x1 {
                    for &kk in self.gm[yy * GW + xx].iter() {
                        let mol = &mut self.mol[kk as usize];
                        if !mol.ativa {
                            continue;
                        }
                        let dx = mol.x - c.x;
                        let dy = mol.y - c.y;
                        if dx * dx + dy * dy > alcance * alcance {
                            continue;
                        }
                        let t = mol.t as usize;
                        if c.inv[t] >= cap_inv * SHARE[t] {
                            continue;
                        }
                        let p = (3.0 * g[G_AFIN0 + t] * dt).min(0.9);
                        if self.rng.f() < p {
                            mol.ativa = false;
                            c.inv[t] += 1.0;
                            if c.total() >= cap_inv {
                                break 'fora;
                            }
                        }
                    }
                }
            }
        }

        // ---- metabolismo ----
        let movendo = if sp2 > 4.0 { 1.0 } else { 0.3 };
        let gasto = 0.12
            + 0.2 * g[G_METAB] * c.m
            + 0.03 * g[G_VISAO]
            + 0.05 * g[G_INTEL]
            + 0.06 * g[G_VEL] * movendo
            + 0.04 * g[G_FOTO]
            + 0.03 * g[G_REGEN]
            + 0.04 * (2.0 - g[G_FRAG]).max(0.0);
        c.energia -= gasto * dt;
        if c.energia < cap_e * 0.9 && c.inv[1] >= 0.5 {
            let n = (1.6 * dt).min(c.inv[1]);
            c.inv[1] -= n;
            c.energia += n * 9.0 * g[G_EFIC];
            c.inv[3] += n * 0.35;
        }
        if g[G_FOTO] > 0.01 && c.inv[4] >= 0.3 {
            let f = (c.inv[4] / 3.0).min(1.0);
            c.energia += 5.0 * g[G_FOTO] * f * dt;
            c.inv[4] = (c.inv[4] - 0.025 * g[G_FOTO] * dt).max(0.0);
        }
        c.energia = c.energia.min(cap_e);

        // excreção de resíduo (molécula branca volta para a água)
        let ex = c.inv[3] * dt * 0.12 * (0.4 + g[G_FOLEGO]);
        c.inv[3] = (c.inv[3] - ex).max(0.0);
        c.acum_ex += ex;
        while c.acum_ex >= 1.0 {
            c.acum_ex -= 1.0;
            let a = self.rng.f() * DPI;
            nuvo.push(Mol {
                x: (c.x + a.cos() * raio * 1.1).clamp(2.0, LARG - 2.0),
                y: (c.y + a.sin() * raio * 1.1).clamp(2.0, ALT - 2.0),
                vx: a.cos() * 12.0,
                vy: a.sin() * 12.0,
                t: 3,
                ativa: true,
            });
        }

        // ---- crescimento e divisão ----
        let lim = limiar(&g);
        if c.div == 0.0 && c.m < lim && c.inv[0] >= 1.0 && c.energia >= 3.0 {
            let n = (1.1 * dt * (0.5 + 0.5 * g[G_METAB])).min(c.inv[0]);
            let cof = if c.inv[2] >= 0.25 * n { 1.0 } else { 0.35 };
            c.inv[0] -= n;
            c.inv[2] = (c.inv[2] - 0.25 * n).max(0.0);
            c.energia -= n * 2.2;
            c.m += n * 0.17 * cof;
        }
        if c.div == 0.0 && c.m >= lim && c.energia >= 0.4 * cap_e && self.cel.len() + filhos.len() < MAX_CEL {
            c.div = 0.001;
        }
        if c.div > 0.0 {
            c.div += dt / 4.0;
            if c.div >= 1.0 {
                let mut f = c.clone();
                f.id = self.prox_id;
                self.prox_id += 1;
                f.geracao = c.geracao + 1;
                f.idade = 0.0;
                f.div = 0.0;
                c.div = 0.0;
                c.m = (c.m * 0.5).max(0.5);
                f.m = c.m;
                c.energia *= 0.5;
                f.energia = c.energia;
                for t in 0..NT {
                    c.inv[t] *= 0.5;
                    f.inv[t] = c.inv[t];
                }
                let (sn, cs) = c.ang.sin_cos();
                let off = raio * 0.9;
                c.x -= cs * off * 0.5;
                c.y -= sn * off * 0.5;
                f.x = (c.x + cs * off).clamp(10.0, LARG - 10.0);
                f.y = (c.y + sn * off).clamp(10.0, ALT - 10.0);
                f.vx = c.vx + cs * 8.0;
                f.vy = c.vy + sn * 8.0;
                // toda divisão tem um errinho de cópia
                let forca = 0.5 + self.mutacao.clamp(0.0, 1.0) * 1.5;
                let (gene, tipo, antes, depois) = mutar(&mut f.g, &mut self.rng, forca);
                f.ult_gene = gene as u8;
                f.ult_tipo = tipo;
                f.ult_antes = antes;
                f.ult_depois = depois;
                f.n_mut = c.n_mut + 1;
                f.vida = f.vida_max();
                f.estado = 0;
                f.pensar = 0.0;
                f.tem_alvo = false;
                f.tem_mem = false;
                self.nasc += 1;
                filhos.push(f);
            }
        }

        // ---- predação (só quem tem agressividade) ----
        if g[G_AGRES] > 0.35 {
            let (x0, x1, y0, y1) = faixa(c.x, c.y, raio + 60.0);
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    for &kk in self.gc[yy * GW + xx].iter() {
                        let kk = kk as usize;
                        if kk == i {
                            continue;
                        }
                        let o = &mut self.cel[kk];
                        if !o.viva {
                            continue;
                        }
                        let dx = o.x - c.x;
                        let dy = o.y - c.y;
                        let orad = o.raio();
                        let cont = raio + orad * 0.7;
                        if dx * dx + dy * dy < cont * cont && orad < raio * 0.95 && distancia_genes(&g, &o.g) >= 0.12 {
                            let dmg = 5.0 * g[G_AGRES] * o.g[G_FRAG].max(0.2) * dt * (0.5 + 0.5 * g[G_VEL].min(1.5));
                            o.vida -= dmg;
                            if o.vida <= 0.0 {
                                o.viva = false;
                                c.energia = (c.energia + 12.0 * o.m).min(cap_e);
                                let corpo = (o.m * 4.0) as usize;
                                derramar(nuvo, &mut self.rng, o.x, o.y, &o.inv, orad, corpo);
                                self.mortes += 1;
                            }
                        }
                    }
                }
            }
        }

        // ---- dano e morte ----
        let mut dano = 0.0f32;
        let tol = 4.0 * g[G_FOLEGO] * c.m;
        if c.inv[3] > tol {
            dano += (c.inv[3] - tol) * 0.05;
        }
        if c.energia <= 0.0 {
            dano += 0.5;
            c.energia = 0.0;
        }
        let util = 600.0 * g[G_LONGEV];
        if c.idade > util {
            dano += 0.4 * (1.0 + (c.idade - util) / util);
        }
        let tt = 35.0 * g[G_TEMP].clamp(0.3, 3.0);
        let est = ((self.temp - 25.0).abs() / tt - 1.0).max(0.0);
        if est > 0.0 {
            dano += 0.6 * est.min(3.0);
        }
        c.vida -= dano * dt;
        if c.energia > 0.5 * cap_e && c.vida < vmax {
            c.vida += 0.06 * g[G_REGEN] * dt;
        }
        c.vida = c.vida.min(vmax);
        if c.vida <= 0.0 {
            c.viva = false;
            let corpo = (c.m * 4.0) as usize;
            derramar(nuvo, &mut self.rng, c.x, c.y, &c.inv, raio, corpo);
            self.mortes += 1;
        }
        self.cel[i] = c;
    }

    // ---------- interação ----------
    pub fn criar_molecula(&mut self, x: f32, y: f32, tipo: i32) {
        for _ in 0..8 {
            if self.mol.len() >= MAX_MOL + 400 {
                break;
            }
            let t = if tipo >= 0 && (tipo as usize) < NT { tipo as usize } else { self.tipo_amb() };
            let m = mol_em(&mut self.rng, x, y, 22.0, t);
            self.mol.push(m);
        }
    }

    pub fn criar_celula(&mut self, x: f32, y: f32) -> bool {
        if self.cel.len() >= MAX_CEL {
            return false;
        }
        let mut g = self.fundador;
        for i in 0..NG {
            g[i] *= 1.0 + self.rng.n() * 0.04;
        }
        limites(&mut g);
        let id = self.prox_id;
        self.prox_id += 1;
        let ang = self.rng.f() * DPI;
        let mut c = Cel::nova(id, x.clamp(30.0, LARG - 30.0), y.clamp(30.0, ALT - 30.0), g, ang);
        // o interior vem do que a água ao redor tinha (respeitando a cota de cada cor)
        let cap = c.cap_inv();
        for m in self.mol.iter_mut() {
            if !m.ativa {
                continue;
            }
            let dx = m.x - c.x;
            let dy = m.y - c.y;
            let t = m.t as usize;
            if dx * dx + dy * dy < 6400.0 && c.total() < cap * 0.6 && c.inv[t] < cap * SHARE[t] * 0.6 {
                m.ativa = false;
                c.inv[t] += 1.0;
            }
        }
        for _ in 0..3 {
            let t = self.tipo_amb();
            if c.inv[t] < cap * SHARE[t] {
                c.inv[t] += 1.0;
            }
        }
        c.energia = c.cap_energia() * 0.6;
        self.cel.push(c);
        true
    }

    pub fn remover(&mut self, x: f32, y: f32, r: f32) -> i32 {
        let mut n = 0;
        for c in self.cel.iter_mut() {
            if !c.viva {
                continue;
            }
            let dx = c.x - x;
            let dy = c.y - y;
            let rr = r + c.raio();
            if dx * dx + dy * dy < rr * rr {
                c.viva = false;
                n += 1;
            }
        }
        for m in self.mol.iter_mut() {
            if !m.ativa {
                continue;
            }
            let dx = m.x - x;
            let dy = m.y - y;
            if dx * dx + dy * dy < r * r {
                m.ativa = false;
                n += 1;
            }
        }
        n
    }

    pub fn escolher(&self, x: f32, y: f32) -> Option<u32> {
        let mut best: Option<(f32, u32)> = None;
        for c in self.cel.iter() {
            if !c.viva {
                continue;
            }
            let dx = c.x - x;
            let dy = c.y - y;
            let d = (dx * dx + dy * dy).sqrt();
            if d <= c.raio() + 8.0 && best.map_or(true, |b| d < b.0) {
                best = Some((d, c.id));
            }
        }
        best.map(|b| b.1)
    }

    pub fn achar(&self, id: u32) -> Option<&Cel> {
        self.cel.iter().find(|c| c.id == id && c.viva)
    }

    pub fn info(&self, id: u32) -> String {
        let c = match self.achar(id) {
            Some(c) => c,
            None => return String::new(),
        };
        let est = ["vagando", "buscando comida", "fugindo", "caçando", "sociável"][(c.estado as usize).min(4)];
        let mut s = format!(
            "Célula #{}  geração {}  idade {:.0}s\nVida {:.1}/{:.1}  Energia {:.1}/{:.1}  Massa {:.2}\nIA: {}\nInterior:",
            c.id, c.geracao, c.idade, c.vida, c.vida_max(), c.energia, c.cap_energia(), c.m, est
        );
        for t in 0..NT {
            if c.inv[t] >= 0.5 {
                s += &format!(" {} {:.0}", NOMES_COR[t], c.inv[t]);
            }
        }
        s += &format!("\nMutações acumuladas: {}", c.n_mut);
        if c.n_mut > 0 {
            s += &format!(
                "\nÚltimo erro de cópia: {} {:.2} → {:.2} ({})",
                NOMES_GENES[(c.ult_gene as usize).min(NG - 1)],
                c.ult_antes,
                c.ult_depois,
                NOMES_MUT[(c.ult_tipo as usize).min(5)]
            );
        }
        s += "\nGenes:";
        for i in 0..NG {
            if i % 2 == 0 {
                s.push('\n');
            } else {
                s += "  |  ";
            }
            s += &format!("{} {:.2}", NOMES_GENES[i], c.g[i]);
        }
        s
    }

    pub fn resumo(&self) -> String {
        let mut gmax = 0;
        for c in self.cel.iter() {
            if c.geracao > gmax {
                gmax = c.geracao;
            }
        }
        format!(
            "Moléculas {} | Células {} | nascimentos {} | mortes {} | geração máx {}",
            self.mol.len(),
            self.cel.len(),
            self.nasc,
            self.mortes,
            gmax
        )
    }

    // ---------- buffers de desenho (MultiMesh 2D) ----------
    fn pad(buf: &mut Vec<f32>, passo: usize) {
        let n = buf.len() / passo;
        let alvo = ((n + 63) / 64) * 64;
        buf.resize(alvo * passo, 0.0);
    }

    pub fn render_mol(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<f32> {
        let mut b: Vec<f32> = Vec::with_capacity(self.mol.len() * 12);
        let s = R_MOL * 2.0;
        for m in self.mol.iter() {
            if !m.ativa || m.x < x0 || m.x > x1 || m.y < y0 || m.y > y1 {
                continue;
            }
            let c = PALETA[(m.t as usize).min(NT - 1)];
            b.extend_from_slice(&[s, 0.0, 0.0, m.x, 0.0, s, 0.0, m.y, c[0], c[1], c[2], 1.0]);
        }
        Self::pad(&mut b, 12);
        b
    }

    pub fn render_cel(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<f32> {
        let mut b: Vec<f32> = Vec::with_capacity(self.cel.len() * 16);
        for c in self.cel.iter() {
            if !c.viva {
                continue;
            }
            let r = c.raio();
            if c.x + r < x0 || c.x - r > x1 || c.y + r < y0 || c.y - r > y1 {
                continue;
            }
            let s = r * 3.85;
            let (sn, cs) = c.ang.sin_cos();
            let col = c.cor();
            let vf = (c.vida / c.vida_max()).clamp(0.0, 1.0);
            let nuc = (0.16 + 0.05 * c.g[G_INTEL].min(3.0) + 0.02 * (c.g[G_TAM] - 1.0)).clamp(0.12, 0.3);
            let seed = (((c.id.wrapping_mul(2_654_435_761)) >> 8) & 0xFFFF) as f32 / 65535.0;
            let ef = (c.energia / c.cap_energia()).clamp(0.0, 1.0);
            b.extend_from_slice(&[
                cs * s, -sn * s, 0.0, c.x, sn * s, cs * s, 0.0, c.y,
                col[0], col[1], col[2], 0.55 + 0.45 * vf,
                nuc, c.div, seed, ef,
            ]);
        }
        Self::pad(&mut b, 16);
        b
    }

    /// moléculas que estão DENTRO das células (o interior mostra o inventário de verdade)
    pub fn render_int(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<f32> {
        let mut b: Vec<f32> = Vec::with_capacity(self.cel.len() * 12 * 12);
        for c in self.cel.iter() {
            if !c.viva {
                continue;
            }
            let r = c.raio();
            if c.x + r < x0 || c.x - r > x1 || c.y + r < y0 || c.y - r > y1 {
                continue;
            }
            let tot = c.total();
            let nd = (tot.ceil() as usize).min(24);
            if nd == 0 {
                continue;
            }
            let (sn, cs) = c.ang.sin_cos();
            let diam = (r * 0.17).clamp(4.2, 8.0);
            let mut k = 0usize;
            'cel: for t in 0..NT {
                let cnt = ((c.inv[t] / tot) * nd as f32).round() as usize;
                for _ in 0..cnt {
                    if k >= 24 {
                        break 'cel;
                    }
                    let h1 = hash01(c.id, k as u32, 1);
                    let h2 = hash01(c.id, k as u32, 2);
                    let a = h1 * DPI + self.t * (0.15 + 0.1 * h2);
                    let rad = (0.22 + 0.56 * h2) * r + (self.t * 1.1 + k as f32).sin() * 0.04 * r;
                    let mut px = c.x + a.cos() * rad;
                    let mut py = c.y + a.sin() * rad;
                    if c.div > 0.0 {
                        let lado = if a.cos() >= 0.0 { 1.0 } else { -1.0 };
                        px += cs * lado * c.div * 0.69 * r;
                        py += sn * lado * c.div * 0.69 * r;
                    }
                    let col = PALETA[t];
                    b.extend_from_slice(&[diam, 0.0, 0.0, px, 0.0, diam, 0.0, py, col[0], col[1], col[2], 0.95]);
                    k += 1;
                }
            }
        }
        Self::pad(&mut b, 12);
        b
    }

    // ---------- salvar / carregar ----------
    pub fn exportar(&self) -> Vec<f32> {
        let mut v: Vec<f32> = vec![
            1.0,
            self.t,
            self.prox_id as f32,
            self.mol.len() as f32,
            self.cel.len() as f32,
            self.nasc as f32,
            self.mortes as f32,
        ];
        for m in self.mol.iter() {
            v.extend_from_slice(&[m.x, m.y, m.vx, m.vy, m.t as f32]);
        }
        for c in self.cel.iter() {
            v.extend_from_slice(&[
                c.id as f32, c.x, c.y, c.vx, c.vy, c.ang, c.energia, c.vida, c.m, c.idade, c.div,
                c.geracao as f32, c.n_mut as f32, c.acum_ex, c.ult_gene as f32, c.ult_tipo as f32,
                c.ult_antes, c.ult_depois,
            ]);
            v.extend_from_slice(&c.g);
            v.extend_from_slice(&c.inv);
        }
        v
    }

    pub fn importar(&mut self, d: &[f32]) -> bool {
        if d.len() < 7 || d[0] != 1.0 {
            return false;
        }
        let nm = d[3] as usize;
        let nc = d[4] as usize;
        if d.len() != 7 + nm * 5 + nc * 47 || nm > MAX_MOL + 600 || nc > MAX_CEL {
            return false;
        }
        let mut mol = Vec::with_capacity(MAX_MOL + 600);
        let mut p = 7;
        for _ in 0..nm {
            mol.push(Mol { x: d[p], y: d[p + 1], vx: d[p + 2], vy: d[p + 3], t: (d[p + 4] as usize).min(NT - 1) as u8, ativa: true });
            p += 5;
        }
        let mut cel = Vec::with_capacity(MAX_CEL);
        for _ in 0..nc {
            let mut g = [0.0f32; NG];
            g.copy_from_slice(&d[p + 18..p + 18 + NG]);
            let mut c = Cel::nova(d[p] as u32, d[p + 1], d[p + 2], g, d[p + 5]);
            c.vx = d[p + 3];
            c.vy = d[p + 4];
            c.energia = d[p + 6];
            c.vida = d[p + 7];
            c.m = d[p + 8];
            c.idade = d[p + 9];
            c.div = d[p + 10];
            c.geracao = d[p + 11] as u32;
            c.n_mut = d[p + 12] as u32;
            c.acum_ex = d[p + 13];
            c.ult_gene = (d[p + 14] as usize).min(NG - 1) as u8;
            c.ult_tipo = (d[p + 15] as usize).min(5) as u8;
            c.ult_antes = d[p + 16];
            c.ult_depois = d[p + 17];
            for t in 0..NT {
                c.inv[t] = d[p + 18 + NG + t];
            }
            cel.push(c);
            p += 47;
        }
        self.t = d[1];
        self.prox_id = d[2] as u32;
        self.nasc = d[5] as u32;
        self.mortes = d[6] as u32;
        self.mol = mol;
        self.cel = cel;
        true
    }
}

// ---------------- ponte com o Godot ----------------
#[derive(GodotClass)]
#[class(init)]
struct MicroSim {
    m: MicroMundo,
}

#[godot_api]
impl MicroSim {
    #[func]
    fn iniciar(&mut self, seed: i64) {
        self.m = MicroMundo::novo(seed as u64);
    }

    #[func]
    fn tamanho(&self) -> Vector2 {
        Vector2::new(LARG, ALT)
    }

    /// segundos de simulação (já multiplicados pela velocidade do jogo)
    #[func]
    fn avancar(&mut self, dt: f32) {
        self.m.avancar(dt);
    }

    #[func]
    fn set_amb(&mut self, temp: f32, mutacao: f32) {
        self.m.temp = temp;
        self.m.mutacao = mutacao;
    }

    #[func]
    fn render_mol(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> PackedFloat32Array {
        PackedFloat32Array::from(self.m.render_mol(x0, y0, x1, y1).as_slice())
    }

    #[func]
    fn render_cel(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> PackedFloat32Array {
        PackedFloat32Array::from(self.m.render_cel(x0, y0, x1, y1).as_slice())
    }

    #[func]
    fn render_int(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> PackedFloat32Array {
        PackedFloat32Array::from(self.m.render_int(x0, y0, x1, y1).as_slice())
    }

    #[func]
    fn criar_molecula(&mut self, x: f32, y: f32, tipo: i32) {
        self.m.criar_molecula(x, y, tipo);
    }

    #[func]
    fn criar_celula(&mut self, x: f32, y: f32) -> bool {
        self.m.criar_celula(x, y)
    }

    #[func]
    fn remover(&mut self, x: f32, y: f32, r: f32) -> i32 {
        self.m.remover(x, y, r)
    }

    /// id da célula sob o ponto, ou -1
    #[func]
    fn escolher(&self, x: f32, y: f32) -> i64 {
        match self.m.escolher(x, y) {
            Some(id) => id as i64,
            None => -1,
        }
    }

    #[func]
    fn info(&self, id: i64) -> GString {
        GString::from(self.m.info(id as u32).as_str())
    }

    /// (x, y, raio); raio negativo = célula não existe mais
    #[func]
    fn pos_celula(&self, id: i64) -> Vector3 {
        match self.m.achar(id as u32) {
            Some(c) => Vector3::new(c.x, c.y, c.raio()),
            None => Vector3::new(0.0, 0.0, -1.0),
        }
    }

    #[func]
    fn resumo(&self) -> GString {
        GString::from(self.m.resumo().as_str())
    }

    #[func]
    fn exportar(&self) -> PackedFloat32Array {
        PackedFloat32Array::from(self.m.exportar().as_slice())
    }

    #[func]
    fn importar(&mut self, seed: i64, dados: PackedFloat32Array) -> bool {
        let mut w = MicroMundo::novo(seed as u64);
        if w.importar(dados.as_slice()) {
            self.m = w;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn roda_e_desenha() {
        let mut w = MicroMundo::novo(7);
        for i in 0..6 {
            assert!(w.criar_celula(300.0 + 120.0 * i as f32, 500.0));
        }
        for _ in 0..300 {
            w.avancar(0.5);
        }
        assert!(w.mol.len() <= MAX_MOL + 600);
        assert!(w.cel.len() <= MAX_CEL);
        assert_eq!(w.render_mol(0.0, 0.0, LARG, ALT).len() % (12 * 64), 0);
        assert_eq!(w.render_cel(0.0, 0.0, LARG, ALT).len() % (16 * 64), 0);
        assert_eq!(w.render_int(0.0, 0.0, LARG, ALT).len() % (12 * 64), 0);
    }

    #[test]
    fn divide_e_sempre_muta() {
        let mut w = MicroMundo::novo(3);
        w.criar_celula(1200.0, 750.0);
        for k in 0..900usize {
            w.mol.push(Mol {
                x: 1200.0 + ((k % 30) as f32 - 15.0) * 7.0,
                y: 750.0 + ((k / 30) as f32 - 15.0) * 7.0,
                vx: 0.0,
                vy: 0.0,
                t: (k % 3) as u8,
                ativa: true,
            });
        }
        let mut visto = false;
        for _ in 0..3000 {
            w.avancar(0.1);
            if let Some(c) = w.cel.iter().find(|c| c.geracao >= 1) {
                assert!(c.n_mut >= 1, "filha sem mutação");
                visto = true;
                break;
            }
        }
        println!("resumo: {}", w.resumo());
        assert!(visto, "nenhuma divisão: {}", w.resumo());
    }

    #[test]
    fn salva_e_carrega() {
        let mut w = MicroMundo::novo(11);
        w.criar_celula(800.0, 600.0);
        for _ in 0..50 {
            w.avancar(0.5);
        }
        let d = w.exportar();
        let mut u = MicroMundo::novo(11);
        assert!(u.importar(&d));
        assert_eq!(u.cel.len(), w.cel.len());
        assert_eq!(u.mol.len(), w.mol.len());
    }

    #[test]
    fn mutacao_muda_genes() {
        let mut rng = Rng::novo(5);
        let base = genes_base(&mut rng);
        let mut mudou = 0;
        for _ in 0..200 {
            let mut g = base;
            mutar(&mut g, &mut rng, 1.0);
            if distancia_genes(&base, &g) > 0.0 {
                mudou += 1;
            }
        }
        assert!(mudou > 150);
    }
}
