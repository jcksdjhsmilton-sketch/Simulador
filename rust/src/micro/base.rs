//! Regras soltas: limite da célula, distância genética, mutação de gene, genes de nascença,
//! a grade espacial (IA barata) e a corrente da água.
use super::*;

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

pub fn limites(g: &mut [f32; NG]) {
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

pub fn genes_base(rng: &mut Rng) -> [f32; NG] {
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

pub fn gi(x: f32) -> usize {
    ((x / GRADE) as usize).min(GW - 1)
}
pub fn gj(y: f32) -> usize {
    ((y / GRADE) as usize).min(GH - 1)
}
pub fn faixa(x: f32, y: f32, rad: f32) -> (usize, usize, usize, usize) {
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

pub fn mol_em(rng: &mut Rng, x: f32, y: f32, raio: f32, t: usize) -> Mol {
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

pub fn derramar(nuvo: &mut Vec<Mol>, rng: &mut Rng, x: f32, y: f32, inv: &[f32; NT], raio: f32, corpo: usize) {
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
