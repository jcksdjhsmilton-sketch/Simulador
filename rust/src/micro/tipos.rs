//! Tipos do mundo microscópico: números aleatórios, molécula, fonte hidrotermal e célula.
use super::*;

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

pub fn hash01(a: u32, b: u32, c: u32) -> f32 {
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
            org: 0,
            ncel: 1,
            planta: false,
            meio: 0,
            promovida: false,
            prog: [0; NTR],
        };
        c.vida = c.vida_max();
        c
    }
    pub fn raio(&self) -> f32 {
        R_BASE * self.g[G_TAM].clamp(0.45, 2.8) * (0.7 + 0.3 * self.m) * (self.ncel.max(1) as f32).powf(0.35)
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
    /// a cor da célula vem do que ela tem dentro; cloroplasto deixa mais verde
    pub fn cor(&self) -> [f32; 3] {
        let pal = [0.80f32, 0.86, 0.84];
        let tot = self.total();
        let mut r = pal;
        if tot >= 0.05 {
            let mut c = [0.0f32; 3];
            for t in 0..NT {
                let w = self.inv[t] / tot;
                for k in 0..3 {
                    c[k] += w * PALETA[t][k];
                }
            }
            let cheio = (tot / (self.cap_inv() * 0.45)).clamp(0.0, 1.0);
            let q = 0.4 + 0.6 * cheio;
            r = [
                pal[0] + (c[0] - pal[0]) * q,
                pal[1] + (c[1] - pal[1]) * q,
                pal[2] + (c[2] - pal[2]) * q,
            ];
        }
        if self.org & (1u16 << 4) != 0 {
            r = [r[0] * 0.82, r[1] * 0.98 + 0.05, r[2] * 0.7];
        }
        r
    }
}
