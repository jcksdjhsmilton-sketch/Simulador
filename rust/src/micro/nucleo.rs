//! Núcleo do mundo: criação, avanço do tempo, grades, movimento das moléculas e emissão.
use super::*;

pub struct MicroMundo {
    pub seed: u64,
    pub rng: Rng,
    pub t: f32,
    pub mol: Vec<Mol>,
    pub cel: Vec<Cel>,
    pub vents: Vec<Vent>,
    pub amb: [f32; NT],
    pub fundador: [f32; NG],
    pub gm: Vec<Vec<u32>>,
    pub gc: Vec<Vec<u32>>,
    pub prox_id: u32,
    pub temp: f32,
    pub mutacao: f32,
    acum_amb: f32,
    pub nasc: u32,
    pub mortes: u32,
    pub meio: u8,
    pub promocoes: Vec<u8>,
    pub n_animais: u32,
    pub n_plantas: u32,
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
            meio: ((seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 33) % N_MEIO as u64) as u8,
            promocoes: Vec::new(),
            n_animais: 0,
            n_plantas: 0,
        };
        for _ in 0..1300 {
            let x = w.rng.r(0.0, LARG);
            let y = w.rng.r(0.0, ALT);
            let t = w.tipo_amb();
            w.mol.push(Mol { x, y, vx: 0.0, vy: 0.0, t: t as u8, ativa: true });
        }
        w
    }

    pub fn tipo_amb(&mut self) -> usize {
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
        let falta = (2000.0 - self.mol.len() as f32).max(0.0);
        self.acum_amb += falta * dt * 0.02;
        while self.acum_amb >= 1.0 {
            self.acum_amb -= 1.0;
            let t = self.tipo_amb();
            let x = self.rng.r(0.0, LARG);
            let y = self.rng.r(0.0, ALT);
            self.mol.push(Mol { x, y, vx: 0.0, vy: 0.0, t: t as u8, ativa: true });
        }
        let mut novos: Vec<Mol> = Vec::new();
        for v in self.vents.iter_mut() {
            v.acum += v.taxa * dt * 0.4;
            while v.acum >= 1.0 {
                v.acum -= 1.0;
                let a = self.rng.f() * DPI;
                let d = 12.0 + self.rng.f() * 30.0;
                novos.push(Mol {
                    x: (v.x + a.cos() * d).clamp(2.0, LARG - 2.0),
                    y: (v.y + a.sin() * d).clamp(2.0, ALT - 2.0),
                    vx: a.cos() * 22.0,
                    vy: a.sin() * 22.0,
                    t: v.t,
                    ativa: true,
                });
            }
        }
        for m in novos {
            if self.mol.len() < MAX_MOL + 500 {
                self.mol.push(m);
            }
        }
    }
}
