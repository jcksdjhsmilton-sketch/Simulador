//! Edição de células pelo menu do jogador (organelas, colônia, passos das listas grandes)
//! e o desenho das organelas dentro das células.
use super::*;

/// Tira uma organela (desfaz o efeito que ela deu nos genes).
pub fn perder_org(c: &mut Cel, o: usize) -> bool {
    if o >= N_ORG || !org_tem(c, o) {
        return false;
    }
    c.org &= !(1u16 << o);
    match o {
        O_NUCLEO => { c.g[G_INTEL] -= 0.1; }
        O_PAREDE => { c.g[G_FRAG] += 0.25; c.g[G_VEL] += 0.05; }
        O_MATRIZ => { c.g[G_VIDA] -= 0.2; }
        O_ADESAO => { c.g[G_SOCIAL] -= 0.3; }
        O_CLORO => { c.g[G_FOTO] -= 0.4; }
        O_MITO => { c.g[G_EFIC] -= 0.3; c.g[G_METAB] -= 0.1; }
        O_FLAG => { c.g[G_VEL] -= 0.3; }
        O_CILIO => { c.g[G_VEL] -= 0.15; c.g[G_ESTOMAGO] -= 0.1; }
        O_LUZ => { c.g[G_VISAO] -= 0.3; }
        O_VESIC => { c.g[G_AGRES] -= 0.03; c.g[G_REGEN] -= 0.1; }
        O_AGUA => { c.g[G_ESTOMAGO] -= 0.2; c.g[G_FOLEGO] -= 0.1; }
        _ => {}
    }
    limites(&mut c.g);
    true
}

/// 0 = pode evoluir, 1 = traço de outro meio, 2 = só linhagem animal, 3 = precisa de cloroplasto
pub fn status_traco(c: &Cel, t: usize) -> i32 {
    let tr = &TRACOS[t];
    if tr.meios & (1u8 << c.meio.min(4)) == 0 {
        return 1;
    }
    if tr.linha == 1 && c.planta {
        return 2;
    }
    if tr.linha == 2 && !org_tem(c, O_CLORO) {
        return 3;
    }
    0
}

fn emit(b: &mut Vec<f32>, x: f32, y: f32, sx: f32, sy: f32, rot: f32, col: [f32; 3], a: f32, cust: [f32; 4]) {
    let (sn, cs) = rot.sin_cos();
    b.extend_from_slice(&[
        cs * sx, -sn * sy, 0.0, x, sn * sx, cs * sy, 0.0, y,
        col[0], col[1], col[2], a,
        cust[0], cust[1], cust[2], cust[3],
    ]);
}

impl MicroMundo {
    fn achar_mut(&mut self, id: u32) -> Option<&mut Cel> {
        self.cel.iter_mut().find(|c| c.id == id && c.viva)
    }

    /// 1 = ganhou, 0 = perdeu, -1 = não pode (planta não tem flagelo nem cílios) ou célula não existe
    pub fn alternar_org(&mut self, id: u32, o: usize) -> i32 {
        if o >= N_ORG {
            return -1;
        }
        let c = match self.achar_mut(id) {
            Some(c) => c,
            None => return -1,
        };
        if org_tem(c, o) {
            perder_org(c, o);
            0
        } else if ganhar_org(c, o) {
            1
        } else {
            -1
        }
    }

    /// move o passo de um traço da lista grande. Devolve o novo passo, ou -1 se não pode
    /// (o traço não combina com o meio ou com a linhagem da célula).
    pub fn mudar_traco(&mut self, id: u32, t: usize, delta: i32) -> i32 {
        if t >= NTR {
            return -1;
        }
        let c = match self.achar_mut(id) {
            Some(c) => c,
            None => return -1,
        };
        if delta > 0 && status_traco(c, t) != 0 {
            return -1;
        }
        let tr = &TRACOS[t];
        let est = c.prog[t] as i32;
        let novo = (est + delta).clamp(0, tr.estagios.len() as i32);
        let d = novo - est;
        if d != 0 {
            c.g[tr.gene] += tr.efeito * d as f32;
            limites(&mut c.g);
            c.prog[t] = novo as u8;
        }
        novo
    }

    /// muda quantas células formam o corpo (1 a 60). Colônia precisa de Moléculas de Adesão.
    pub fn mudar_colonia(&mut self, id: u32, delta: i32) -> i32 {
        let c = match self.achar_mut(id) {
            Some(c) => c,
            None => return -1,
        };
        let antes = c.ncel;
        let novo = (antes as i32 + delta).clamp(1, 60) as u16;
        if antes == 1 && novo > 1 {
            c.planta = org_tem(c, O_CLORO);
        }
        c.ncel = novo;
        if novo > 1 && !org_tem(c, O_ADESAO) {
            ganhar_org(c, O_ADESAO);
        }
        novo as i32
    }

    /// [ncel, meio, planta, geração, vida, energia, máscara de organelas, promovida]
    pub fn dados_celula(&self, id: u32) -> Vec<f32> {
        match self.achar(id) {
            Some(c) => vec![
                c.ncel as f32,
                c.meio as f32,
                if c.planta { 1.0 } else { 0.0 },
                c.geracao as f32,
                c.vida,
                c.energia,
                c.org as f32,
                if c.promovida { 1.0 } else { 0.0 },
            ],
            None => Vec::new(),
        }
    }

    pub fn progresso_celula(&self, id: u32) -> Vec<i32> {
        match self.achar(id) {
            Some(c) => c.prog.iter().map(|p| *p as i32).collect(),
            None => Vec::new(),
        }
    }

    pub fn status_traco_celula(&self, id: u32, t: usize) -> i32 {
        match self.achar(id) {
            Some(c) if t < NTR => status_traco(c, t),
            _ => -1,
        }
    }

    /// igual ao render_cel antigo, mas o núcleo só aparece completo (envelope e nucléolo)
    /// quando a célula tem a organela Núcleo (valor negativo = nucleoide primitivo)
    pub fn render_cel_v2(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<f32> {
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
            let nuc = if org_tem(c, O_NUCLEO) { nuc } else { -nuc };
            let seed = (((c.id.wrapping_mul(2_654_435_761)) >> 8) & 0xFFFF) as f32 / 65535.0;
            let ef = (c.energia / c.cap_energia()).clamp(0.0, 1.0);
            b.extend_from_slice(&[
                cs * s, -sn * s, 0.0, c.x, sn * s, cs * s, 0.0, c.y,
                col[0], col[1], col[2], 0.55 + 0.45 * vf,
                nuc, c.div, seed, ef,
            ]);
        }
        let n = b.len() / 16;
        b.resize(((n + 63) / 64) * 64 * 16, 0.0);
        b
    }

    /// organelas e peças de cada célula (16 floats por instância: transformação 2D, cor, dados)
    /// dados.x = tipo: 1 parede, 2 matriz, 3 adesão, 4 cloroplasto, 5 mitocôndria, 6 flagelo,
    /// 7 cílios, 8 receptor de luz, 9 vesícula, 10 armazenamento de água, 11 núcleo de colônia
    pub fn render_org(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<f32> {
        let mut b: Vec<f32> = Vec::with_capacity(self.cel.len() * 16 * 6);
        for c in self.cel.iter() {
            if !c.viva || (c.org == 0 && c.ncel <= 1) {
                continue;
            }
            let r = c.raio();
            let m = r * 2.4;
            if c.x + m < x0 || c.x - m > x1 || c.y + m < y0 || c.y - m > y1 {
                continue;
            }
            let (sn, cs) = c.ang.sin_cos();
            let col = c.cor();
            let vf = (c.vida / c.vida_max()).clamp(0.0, 1.0);
            let al = 0.55 + 0.45 * vf;
            let seed = (((c.id.wrapping_mul(2_654_435_761)) >> 8) & 0xFFFF) as f32 / 65535.0;
            let s = r * 3.85;
            let div = c.div;

            // peças do corpo inteiro (mesmo quadro da célula)
            if org_tem(c, O_MATRIZ) {
                emit(&mut b, c.x, c.y, s, s, c.ang, col, al, [2.0, div, seed, 0.0]);
            }
            if org_tem(c, O_PAREDE) {
                emit(&mut b, c.x, c.y, s, s, c.ang, col, al, [1.0, div, seed, 0.0]);
            }
            if org_tem(c, O_ADESAO) {
                emit(&mut b, c.x, c.y, s, s, c.ang, col, al, [3.0, div, seed, 0.0]);
            }
            if org_tem(c, O_CILIO) {
                emit(&mut b, c.x, c.y, s, s, c.ang, col, al, [7.0, div, seed, 0.0]);
            }
            if org_tem(c, O_FLAG) {
                emit(&mut b, c.x, c.y, s * 2.2, s * 2.2, c.ang, col, al, [6.0, div, seed, 0.0]);
            }

            // quando divide, as peças acompanham o lado em que estão
            let desloc = |a: f32, px: f32, py: f32| -> (f32, f32) {
                if div > 0.0 {
                    let lado = if a.cos() >= 0.0 { 1.0 } else { -1.0 };
                    (px + cs * lado * div * 0.69 * r, py + sn * lado * div * 0.69 * r)
                } else {
                    (px, py)
                }
            };

            // (organela, quantidade, tipo, tamanho em raios, raio mínimo, variação do raio)
            let grupos: [(usize, u32, f32, f32, f32, f32); 4] = [
                (O_AGUA, 1, 10.0, 0.62, 0.50, 0.10),
                (O_CLORO, 3, 4.0, 0.42, 0.46, 0.18),
                (O_MITO, 3, 5.0, 0.40, 0.46, 0.18),
                (O_VESIC, 3, 9.0, 0.20, 0.35, 0.45),
            ];
            for g in grupos.iter() {
                let (o, qtd, tipo, tam, rmin, rvar) = *g;
                if !org_tem(c, o) {
                    continue;
                }
                for k in 0..qtd {
                    let ch = o as u32 * 8 + k;
                    let h1 = hash01(c.id, ch, 11);
                    let h2 = hash01(c.id, ch, 12);
                    let h3 = hash01(c.id, ch, 13);
                    let a = h1 * DPI + self.t * 0.05 * (0.5 + h2);
                    let rad = (rmin + rvar * h2) * r;
                    let (px, py) = desloc(a, c.x + a.cos() * rad, c.y + a.sin() * rad);
                    let rot = h3 * DPI + self.t * 0.1 * (h2 - 0.5);
                    emit(&mut b, px, py, tam * r, tam * r, rot, col, al, [tipo, div, h3, 0.0]);
                }
            }
            if org_tem(c, O_LUZ) {
                let (px, py) = desloc(0.0, c.x + cs * r * 0.86, c.y + sn * r * 0.86);
                emit(&mut b, px, py, 0.24 * r, 0.24 * r, c.ang, col, al, [8.0, div, seed, 0.0]);
            }
            // um ponto escuro por célula da colônia (até 24)
            if c.ncel > 1 {
                let n = (c.ncel as usize).min(24);
                for k in 0..n {
                    let a = k as f32 * 2.399_963 + seed * DPI;
                    let rad = (0.20 + 0.66 * (((k as f32) + 0.5) / (n as f32)).sqrt()) * r;
                    let (px, py) = desloc(a, c.x + a.cos() * rad, c.y + a.sin() * rad);
                    emit(&mut b, px, py, 0.17 * r, 0.17 * r, 0.0, col, al, [11.0, div, seed, 0.0]);
                }
            }
        }
        let n = b.len() / 16;
        b.resize(((n + 63) / 64) * 64 * 16, 0.0);
        b
    }
}
