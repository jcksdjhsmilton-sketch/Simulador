//! Interação do jogador com o microscópio: criar molécula, criar célula, remover,
//! escolher célula, montar os buffers de desenho (MultiMesh) e salvar/carregar.
use super::*;

impl MicroMundo {
    pub fn criar_molecula(&mut self, x: f32, y: f32, tipo: i32) {
        let t = if tipo < 0 { self.tipo_amb() } else { (tipo as usize).min(NT - 1) };
        for _ in 0..8 {
            self.mol.push(Mol {
                x: (x + self.rng.r(-12.0, 12.0)).clamp(2.0, LARG - 2.0),
                y: (y + self.rng.r(-12.0, 12.0)).clamp(2.0, ALT - 2.0),
                vx: self.rng.r(-10.0, 10.0),
                vy: self.rng.r(-10.0, 10.0),
                t: t as u8,
                ativa: true,
            });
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
        c.meio = self.meio;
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
        let r2 = r * r;
        for m in self.mol.iter_mut() {
            if !m.ativa {
                continue;
            }
            let dx = m.x - x;
            let dy = m.y - y;
            if dx * dx + dy * dy < r2 {
                m.ativa = false;
                n += 1;
            }
        }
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
        self.mortes += n as u32;
        n
    }

    /// devolve o id da célula no ponto (a menor que contém o ponto)
    pub fn escolher(&self, x: f32, y: f32) -> Option<u32> {
        let mut melhor: Option<(f32, u32)> = None;
        for c in self.cel.iter() {
            if !c.viva {
                continue;
            }
            let dx = c.x - x;
            let dy = c.y - y;
            let d2 = dx * dx + dy * dy;
            let r = c.raio();
            if d2 <= r * r && melhor.map_or(true, |m| r < m.0) {
                melhor = Some((r, c.id));
            }
        }
        melhor.map(|m| m.1)
    }

    pub fn achar(&self, id: u32) -> Option<&Cel> {
        self.cel.iter().find(|c| c.id == id && c.viva)
    }

    pub fn render_mol(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<f32> {
        let mut b: Vec<f32> = Vec::with_capacity(self.mol.len() * 12);
        for m in self.mol.iter() {
            if !m.ativa || m.x < x0 || m.x > x1 || m.y < y0 || m.y > y1 {
                continue;
            }
            let col = PALETA[(m.t as usize).min(NT - 1)];
            let d = R_MOL * 2.0;
            b.extend_from_slice(&[d, 0.0, 0.0, m.x, 0.0, d, 0.0, m.y, col[0], col[1], col[2], 0.9]);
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

    /// moléculas que estão DENTRO das células (o interior mostra o inventário)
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

    fn pad(buf: &mut Vec<f32>, passo: usize) {
        let n = buf.len() / passo;
        let alvo = ((n + 63) / 64) * 64;
        buf.resize(alvo * passo, 0.0);
    }

    pub fn exportar(&self) -> Vec<f32> {
        let mut v: Vec<f32> = vec![
            2.0,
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
            v.extend_from_slice(&[c.org as f32, c.ncel as f32, if c.planta { 1.0 } else { 0.0 }, c.meio as f32, if c.promovida { 1.0 } else { 0.0 }]);
            for t in 0..NTR {
                v.push(c.prog[t] as f32);
            }
        }
        v
    }

    pub fn importar(&mut self, d: &[f32]) -> bool {
        if d.len() < 7 || (d[0] != 1.0 && d[0] != 2.0) {
            return false;
        }
        let st = if d[0] == 2.0 { 47 + EXTRA } else { 47 };
        let nm = d[3] as usize;
        let nc = d[4] as usize;
        if d.len() != 7 + nm * 5 + nc * st || nm > MAX_MOL + 600 || nc > MAX_CEL {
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
            if st > 47 {
                let q = p + 47;
                c.org = d[q] as u16;
                c.ncel = (d[q + 1] as u16).max(1);
                c.planta = d[q + 2] > 0.5;
                c.meio = (d[q + 3] as usize).min(N_MEIO - 1) as u8;
                c.promovida = d[q + 4] > 0.5;
                for t in 0..NTR {
                    c.prog[t] = d[q + 5 + t] as u8;
                }
            } else {
                c.meio = self.meio;
            }
            cel.push(c);
            p += st;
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
