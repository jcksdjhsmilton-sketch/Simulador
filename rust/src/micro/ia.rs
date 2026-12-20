//! O passo de cada célula: movimento, alimentação, metabolismo, crescimento, divisão,
//! adesão (formar colônia), predação com endossimbiose, dano, morte e a promoção a animal/planta.
use super::*;

impl MicroMundo {
    pub fn passo_celula(&mut self, i: usize, dt: f32, nuvo: &mut Vec<Mol>, filhos: &mut Vec<Cel>) {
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
            if c.div >= 1.0 && c.ncel > 1 {
                // multicelular: a divisão fica no corpo (mais uma célula na colônia)
                c.div = 0.0;
                c.ncel += 1;
                c.m = (c.m * 0.6).max(0.5);
                c.energia *= 0.6;
                let forca = 0.5 + self.mutacao.clamp(0.0, 1.0) * 1.5;
                evoluir_tracos(&mut c, &mut self.rng, forca);
                mutar_org(&mut c, &mut self.rng, forca);
                self.nasc += 1;
            }
            if c.div >= 1.0 && c.ncel <= 1 {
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
                evoluir_tracos(&mut f, &mut self.rng, forca);
                mutar_org(&mut f, &mut self.rng, forca);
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

        // ---- movimento ----
        let mut ax = 0.0f32;
        let mut ay = 0.0f32;
        let vel = 26.0 * g[G_VEL].clamp(0.3, 3.0) / (1.0 + 0.25 * (c.ncel as f32 - 1.0).max(0.0));
        if c.tem_alvo {
            let dx = c.alvo_x - c.x;
            let dy = c.alvo_y - c.y;
            let d = (dx * dx + dy * dy).sqrt().max(0.001);
            ax += dx / d * vel;
            ay += dy / d * vel;
            if d < 8.0 {
                c.tem_alvo = false;
                if c.estado == 1 {
                    c.tem_mem = false;
                }
            }
        } else if c.tem_mem {
            let dx = c.mem_x - c.x;
            let dy = c.mem_y - c.y;
            let d = (dx * dx + dy * dy).sqrt().max(0.001);
            ax += dx / d * vel * 0.5;
            ay += dy / d * vel * 0.5;
        } else {
            let (cx, cy) = corrente(c.x, c.y, self.t);
            ax += cx * 0.08;
            ay += cy * 0.08;
            let mut jx = self.rng.n();
            let mut jy = self.rng.n();
            let jl = (jx * jx + jy * jy).sqrt().max(0.001);
            jx /= jl;
            jy /= jl;
            ax += jx * vel * 0.35;
            ay += jy * vel * 0.35;
        }
        if g[G_SOCIAL] > 0.5 {
            let (x0, x1, y0, y1) = faixa(c.x, c.y, 120.0);
            let mut n = 0u32;
            let mut mex = 0.0f32;
            let mut mey = 0.0f32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    for &kk in self.gc[yy * GW + xx].iter() {
                        let k = kk as usize;
                        if k == i {
                            continue;
                        }
                        let o = &self.cel[k];
                        if !o.viva || distancia_genes(&g, &o.g) >= 0.25 {
                            continue;
                        }
                        let dx = o.x - c.x;
                        let dy = o.y - c.y;
                        let d = (dx * dx + dy * dy).sqrt().max(0.001);
                        if d < 90.0 {
                            mex += dx / d;
                            mey += dy / d;
                            n += 1;
                        }
                    }
                }
            }
            if n > 0 {
                ax += mex / n as f32 * 12.0;
                ay += mey / n as f32 * 12.0;
            }
        }
        let k = (1.2 * dt).min(0.9);
        c.vx += ax * dt;
        c.vy += ay * dt;
        c.vx -= c.vx * k;
        c.vy -= c.vy * k;
        c.x += c.vx * dt;
        c.y += c.vy * dt;
        if c.x < 12.0 {
            c.x = 12.0;
            c.vx = c.vx.abs();
        } else if c.x > LARG - 12.0 {
            c.x = LARG - 12.0;
            c.vx = -c.vx.abs();
        }
        if c.y < 12.0 {
            c.y = 12.0;
            c.vy = c.vy.abs();
        } else if c.y > ALT - 12.0 {
            c.y = ALT - 12.0;
            c.vy = -c.vy.abs();
        }
        c.ang += dt * 0.35 * (1.0 + 0.1 * self.rng.n());

        // ---- alimentação ----
        let mut comeu = 0.0f32;
        let (x0, x1, y0, y1) = faixa(c.x, c.y, raio + 14.0);
        for yy in y0..=y1 {
            for xx in x0..=x1 {
                let base = yy * GW + xx;
                for n2 in 0..self.gm[base].len() {
                    let kk = self.gm[base][n2] as usize;
                    let m = self.mol[kk];
                    if !m.ativa {
                        continue;
                    }
                    let dx = m.x - c.x;
                    let dy = m.y - c.y;
                    let t = m.t as usize;
                    let alcance = raio + 8.0;
                    if dx * dx + dy * dy > alcance * alcance {
                        continue;
                    }
                    let cap = cap_inv * SHARE[t];
                    if c.inv[t] >= cap {
                        continue;
                    }
                    self.mol[kk].ativa = false;
                    c.inv[t] += 1.0;
                    comeu += 1.0;
                }
            }
        }
        if comeu > 0.0 {
            // digestão: rende mais com mitocôndria
            let ef = g[G_EFIC] * (1.0 + 0.4 * org_tem(&c, O_MITO) as i32 as f32);
            let ganho = comeu * 2.0 * (0.6 + 0.4 * ef) * (1.0 + 0.05 * g[G_ESTOMAGO]);
            c.energia = (c.energia + ganho).min(cap_e);
        }
        // fotossíntese: cloroplasto rende energia do ambiente
        if org_tem(&c, O_CLORO) {
            let luz = (1.0 - (c.inv[3] / cap_inv.max(0.01))).clamp(0.15, 1.0);
            c.energia = (c.energia + dt * 2.2 * g[G_FOTO] * luz).min(cap_e);
        }

        // ---- metabolismo: viver custa energia (colônia grande gasta mais, mitocôndria poupa) ----
        let colonia = (c.ncel.max(1) as f32).powf(0.6);
        let poupa = if org_tem(&c, O_MITO) { 0.75 } else { 1.0 };
        let gasto = (0.12
            + 0.2 * g[G_METAB] * c.m
            + 0.03 * g[G_VISAO]
            + 0.05 * g[G_INTEL]
            + 0.06 * g[G_VEL]
            + 0.03 * g[G_REGEN]
            + 0.04 * (2.0 - g[G_FRAG]).max(0.0))
            * colonia
            * poupa;
        c.energia -= gasto * dt;

        self.cel[i] = c;

        // ---- multicelular: duas células com adesão se grudam ----
        self.fundir(i);
        let mut c = self.cel[i].clone();

        // ---- predação (só quem tem agressividade) ----
        if c.g[G_AGRES] > 0.35 {
            let raio = c.raio();
            let (x0, x1, y0, y1) = faixa(c.x, c.y, raio + 60.0);
            let mut presas: Vec<usize> = Vec::new();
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
                        let dx = o.x - c.x;
                        let dy = o.y - c.y;
                        let cont = raio + o.raio() * 0.7;
                        if dx * dx + dy * dy < cont * cont
                            && o.raio() < raio * 0.95
                            && distancia_genes(&c.g, &o.g) >= 0.12
                        {
                            presas.push(kk);
                        }
                    }
                }
            }
            for kk in presas {
                if !self.cel[kk].viva {
                    continue;
                }
                let (ox, oy, orad, om, ofrag, oinv) = {
                    let o = &self.cel[kk];
                    (o.x, o.y, o.raio(), o.m, o.g[G_FRAG], o.inv)
                };
                let dmg = 5.0 * c.g[G_AGRES] * ofrag.max(0.2) * dt * (0.5 + 0.5 * c.g[G_VEL].min(1.5));
                self.cel[kk].vida -= dmg;
                if self.cel[kk].vida <= 0.0 {
                    self.cel[kk].viva = false;
                    // engolida: às vezes não é digerida e vira uma organela nova dentro dela
                    let endo = self.rng.f() < 0.18;
                    let oi = self.rng.i(N_ORG);
                    if !(endo && ganhar_org(&mut c, oi)) {
                        c.energia = (c.energia + 12.0 * om).min(cap_e);
                    }
                    let corpo = (om * 4.0) as usize;
                    derramar(nuvo, &mut self.rng, ox, oy, &oinv, orad, corpo);
                    self.mortes += 1;
                }
            }
        }

        // ---- dano e morte ----
        let mut dano = 0.0f32;
        let tol = 4.0 * c.g[G_FOLEGO] * c.m;
        if c.inv[3] > tol {
            dano += (c.inv[3] - tol) * 0.05;
        }
        if c.energia <= 0.0 {
            dano += 0.5;
            c.energia = 0.0;
        }
        let util = 600.0 * c.g[G_LONGEV];
        if c.idade > util {
            dano += 0.4 * (1.0 + (c.idade - util) / util);
        }
        let tt = 35.0 * c.g[G_TEMP].clamp(0.3, 3.0);
        let est = ((self.temp - 25.0).abs() / tt - 1.0).max(0.0);
        if est > 0.0 {
            dano += 0.6 * est.min(3.0);
        }
        c.vida -= dano * dt;
        if c.energia > 0.5 * cap_e && c.vida < vmax {
            c.vida += 0.06 * c.g[G_REGEN] * dt;
        }
        c.vida = c.vida.min(vmax);
        if c.vida <= 0.0 {
            c.viva = false;
            let corpo = (c.m * 4.0) as usize;
            derramar(nuvo, &mut self.rng, c.x, c.y, &c.inv, c.raio(), corpo);
            self.mortes += 1;
        }

        // ---- 20 células (15 se vegetal): vira ANIMAL / PLANTA e vai para o planeta 3D ----
        let req = if c.planta { REQ_PLANTA } else { REQ_ANIMAL };
        if c.viva && !c.promovida && c.ncel >= req {
            c.promovida = true;
            c.viva = false;
            self.promocoes.push(if c.planta { 3 } else { 2 });
            if c.planta {
                self.n_plantas += 1;
            } else {
                self.n_animais += 1;
            }
        }
        self.cel[i] = c;
    }
}
