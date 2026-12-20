//! Pensamento da célula (IA leve, tipo WorldBox) e os textos de informação do jogador.
use super::*;

impl MicroMundo {
    /// Só roda de tempos em tempos (mais inteligente = pensa mais). Escolhe um alvo e um estado.
    pub fn pensar(&mut self, i: usize, c: &mut Cel) {
        let g = c.g;
        let intel = g[G_INTEL];
        c.pensar = (0.35 + self.rng.f() * 0.35) / (0.6 + 0.4 * intel.min(2.5));
        let raio = c.raio();
        let alc = 90.0 * g[G_VISAO] * (0.6 + 0.4 * intel.min(2.5));
        let cap_e = c.cap_energia();
        let fome = (1.0 - c.energia / cap_e).clamp(0.0, 1.0);
        let quer_aderir = org_tem(c, O_ADESAO);

        let mut perigo: Option<(f32, f32, f32)> = None;
        let mut presa: Option<(f32, f32, f32)> = None;
        let mut parente: Option<(f32, f32, f32)> = None;
        let mut parceiro: Option<(f32, f32, f32)> = None;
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
                    // quem tem Moléculas de Adesão procura outra célula igual (mesmo meio) para se juntar
                    if quer_aderir
                        && o.org & (1u16 << O_ADESAO) != 0
                        && o.meio == c.meio
                        && !o.promovida
                        && parceiro.map_or(true, |p| d2 < p.0)
                    {
                        parceiro = Some((d2, o.x, o.y));
                    }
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
        if let Some(p) = parceiro {
            if fome < 0.6 && self.rng.f() < 0.7 {
                c.alvo_x = p.1;
                c.alvo_y = p.2;
                c.tem_alvo = true;
                c.estado = 4;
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

    pub fn info(&self, id: u32) -> String {
        let c = match self.achar(id) {
            Some(c) => c,
            None => return String::new(),
        };
        let est = ["vagando", "buscando comida", "fugindo", "caçando", "sociável"][(c.estado as usize).min(4)];
        let tipo = if c.ncel > 1 {
            if c.planta { "Colônia vegetal" } else { "Colônia animal" }
        } else if c.planta {
            "Célula (linhagem vegetal)"
        } else {
            "Célula"
        };
        let meta = if c.planta { REQ_PLANTA } else { REQ_ANIMAL };
        let mut s = format!(
            "{} #{}  geração {}  idade {:.0}s\nMeio de origem: {}\nCélulas juntas: {} (meta {})\nVida {:.1}/{:.1}  Energia {:.1}/{:.1}\nIA: {}\nInterior:",
            tipo, c.id, c.geracao, c.idade, NOMES_MEIO[(c.meio as usize).min(N_MEIO - 1)], c.ncel, meta,
            c.vida, c.vida_max(), c.energia, c.cap_energia(), est
        );
        for t in 0..NT {
            if c.inv[t] >= 0.5 {
                s += &format!(" {} {:.0}", NOMES_COR[t], c.inv[t]);
            }
        }
        let mut orgs: Vec<&str> = Vec::new();
        for o in 0..N_ORG {
            if org_tem(c, o) {
                orgs.push(NOMES_ORG[o]);
            }
        }
        s += &format!("\nOrganelas: {}", if orgs.is_empty() { "nenhuma".to_string() } else { orgs.join(", ") });
        let mut tem_traco = false;
        for t in 0..NTR {
            let p = c.prog[t] as usize;
            if p > 0 {
                if !tem_traco {
                    s += "\nAdaptações:";
                    tem_traco = true;
                }
                let tr = &TRACOS[t];
                s += &format!("\n  {} {}/{}: {}", tr.nome, p, tr.estagios.len(), tr.estagios[(p - 1).min(tr.estagios.len() - 1)]);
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
        let mut maior = 1u16;
        for c in self.cel.iter() {
            if c.geracao > gmax {
                gmax = c.geracao;
            }
            if c.ncel > maior {
                maior = c.ncel;
            }
        }
        format!(
            "Meio: {} | Moléculas {} | Células {} | maior colônia {} | geração máx {} | animais {} | plantas {}",
            NOMES_MEIO[(self.meio as usize).min(N_MEIO - 1)],
            self.mol.len(),
            self.cel.len(),
            maior,
            gmax,
            self.n_animais,
            self.n_plantas
        )
    }
}
