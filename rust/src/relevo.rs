//! Relevo independente do nível do mar: o terreno guarda altura e ruídos por vértice,
//! e o shader decide praia, fundo do mar, gelo, vegetação e lava (tudo animado).
//! Inclui resolução variável (LOD) e saias anti-fresta.

use crate::sim::{chunk_dir, fbm, value_noise, Mundo, AMP, CAP, G, RAIO, V3};

#[derive(Default)]
pub struct Agua {
    /// água: vértices na esfera de raio RAIO (o shader sobe até o nível do mar)
    pub v: Vec<V3>,
    pub n: Vec<V3>,
    pub i: Vec<i32>,
    /// uv da água: x = altura do leito
    pub wuv: Vec<[f32; 2]>,
    /// uv do terreno: x = altura, y = mancha de vegetação
    pub tuv: Vec<[f32; 2]>,
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V3, s: f32) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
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

fn tri(p: &[V3], out: &mut Vec<i32>, a: i32, b: i32, c: i32) {
    let pa = p[a as usize];
    let pb = p[b as usize];
    let pc = p[c as usize];
    let nrm = cross(sub(pb, pa), sub(pc, pa));
    // Godot: face frontal = sentido horário visto de fora
    if dot(nrm, pa) > 0.0 {
        out.extend_from_slice(&[a, c, b]);
    } else {
        out.extend_from_slice(&[a, b, c]);
    }
}

/// raio do mundo na direção d (terra ou superfície da água)
pub fn raio_em(m: &Mundo, d: V3) -> f32 {
    let d = norm(d);
    RAIO + m.altura(d).max(m.nivel_mar()) * AMP
}

/// altura normalizada do terreno (-1..1) na direção d
pub fn altura_em(m: &Mundo, d: V3) -> f32 {
    m.altura(norm(d))
}

/// Gera o chunk com n x n vértices. Terreno em m.cv/cn/cc/ci + ag.tuv:
///   cc = [ruído de cor, ruído de lava, 0], tuv = [altura, mancha de vegetação].
/// A água fica em ag (v/n/i/wuv).
pub fn gerar_chunk_n(m: &mut Mundo, ag: &mut Agua, face: i32, cx: i32, cy: i32, n: usize) {
    let n = n.clamp(5, 65);
    let b = n + 2;
    let gf = G as f32;
    let nm1 = (n - 1) as f32;
    let mut pos = vec![[0f32; 3]; b * b];
    let mut dirs = vec![[0f32; 3]; b * b];
    let mut hs = vec![0f32; b * b];
    for j in 0..b {
        for i in 0..b {
            let fu = (cx as f32 + (i as f32 - 1.0) / nm1) / gf;
            let fv = (cy as f32 + (j as f32 - 1.0) / nm1) / gf;
            let d = chunk_dir(face, fu, fv);
            let h = m.altura(d);
            pos[j * b + i] = mul(d, RAIO + h * AMP);
            dirs[j * b + i] = d;
            hs[j * b + i] = h;
        }
    }
    m.cv.clear();
    m.cn.clear();
    m.cc.clear();
    m.ci.clear();
    ag.v.clear();
    ag.n.clear();
    ag.i.clear();
    ag.wuv.clear();
    ag.tuv.clear();
    let ns = m.nseed;
    let mut hmin = f32::MAX;
    for j in 1..=n {
        for i in 1..=n {
            let k = j * b + i;
            let du = sub(pos[k + 1], pos[k - 1]);
            let dv = sub(pos[k + b], pos[k - b]);
            let mut nr = norm(cross(du, dv));
            if dot(nr, dirs[k]) < 0.0 {
                nr = mul(nr, -1.0);
            }
            let h = hs[k];
            let d = dirs[k];
            let patch = (fbm(ns ^ 0x31, [d[0] * 9.0, d[1] * 9.0, d[2] * 9.0], 3) * 1.5 + 0.75)
                .clamp(0.0, 1.0);
            let var = (value_noise(ns ^ 0xA5A5, [d[0] * 70.0, d[1] * 70.0, d[2] * 70.0]) * 0.5 + 0.5)
                .clamp(0.0, 1.0);
            let lava = (fbm(ns ^ 0x77, [d[0] * 7.0, d[1] * 7.0, d[2] * 7.0], 3) * 1.6 + 0.5)
                .clamp(0.0, 1.0);
            m.cv.push(pos[k]);
            m.cn.push(nr);
            m.cc.push([var, lava, 0.0]);
            ag.tuv.push([h, patch]);
            if h < hmin {
                hmin = h;
            }
        }
    }
    for j in 0..(n - 1) {
        for i in 0..(n - 1) {
            let a = (j * n + i) as i32;
            let bb = a + 1;
            let c = a + n as i32;
            let dd = c + 1;
            tri(&m.cv, &mut m.ci, a, bb, c);
            tri(&m.cv, &mut m.ci, bb, dd, c);
        }
    }

    // saia: parede para baixo no contorno, esconde frestas entre LODs
    let mut per: Vec<usize> = Vec::with_capacity(4 * n);
    for i in 0..n {
        per.push(i);
    }
    for j in 1..n {
        per.push(j * n + n - 1);
    }
    for i in (0..n - 1).rev() {
        per.push((n - 1) * n + i);
    }
    for j in (1..n - 1).rev() {
        per.push(j * n);
    }
    let base = m.cv.len();
    for &q in &per {
        let p = m.cv[q];
        let nn = m.cn[q];
        let cc = m.cc[q];
        let uv = ag.tuv[q];
        let dn = norm(p);
        m.cv.push(sub(p, mul(dn, 1.0)));
        m.cn.push(nn);
        m.cc.push(cc);
        ag.tuv.push(uv);
    }
    let cnt = per.len();
    for k in 0..cnt {
        let k2 = (k + 1) % cnt;
        let a = per[k] as i32;
        let bb = per[k2] as i32;
        let c = (base + k) as i32;
        let dd = (base + k2) as i32;
        tri(&m.cv, &mut m.ci, a, bb, c);
        tri(&m.cv, &mut m.ci, bb, dd, c);
    }

    // malha de água (o shader define o nível do mar, então pode subir e descer animado)
    if hmin < 0.95 {
        for j in 1..=n {
            for i in 1..=n {
                let k = j * b + i;
                let d = dirs[k];
                ag.v.push(mul(d, RAIO));
                ag.n.push(d);
                ag.wuv.push([hs[k], 0.0]);
            }
        }
        for j in 0..(n - 1) {
            for i in 0..(n - 1) {
                let a = (j * n + i) as i32;
                let bb = a + 1;
                let c = a + n as i32;
                let dd = c + 1;
                tri(&ag.v, &mut ag.i, a, bb, c);
                tri(&ag.v, &mut ag.i, bb, dd, c);
            }
        }
    }
}

fn recontar(m: &mut Mundo) {
    let mut c = [0u32; 6];
    for e in &m.ents {
        c[(e.tipo as usize).min(5)] += 1;
    }
    m.cont = c;
    m.veg = (((c[3] as f32) + (c[4] as f32) * 2.0 + (c[5] as f32) * 0.3) / 150.0).clamp(0.0, 1.0);
}

/// remove toda a vida num raio (unidades do mundo) ao redor de d
pub fn remover(m: &mut Mundo, d: V3, raio: f32) -> i32 {
    let d = norm(d);
    let antes = m.ents.len();
    m.ents.retain(|e| {
        let q = sub(e.dir, d);
        dot(q, q).sqrt() * RAIO > raio
    });
    recontar(m);
    (antes - m.ents.len()) as i32
}

/// seres aquáticos ficam um pouco abaixo da superfície da água
pub fn ajustar_submersos(m: &Mundo, buf: &mut [f32]) {
    let s = m.nivel_mar();
    for (k, e) in m.ents.iter().enumerate().take(CAP) {
        let aquatico = e.tipo == 0 || e.tipo == 1 || (e.tipo == 2 && e.variante == 1);
        if !aquatico || e.h >= s {
            continue;
        }
        let o = k * 16;
        if o + 11 >= buf.len() {
            break;
        }
        let dpt = ((s - e.h) * AMP * 0.5).min(0.8);
        buf[o + 3] -= e.dir[0] * dpt;
        buf[o + 7] -= e.dir[1] * dpt;
        buf[o + 11] -= e.dir[2] * dpt;
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn chunk_fino_com_saia_e_agua() {
        let mut m = Mundo::novo(3);
        let mut ag = Agua::default();
        gerar_chunk_n(&mut m, &mut ag, 2, 3, 4, 33);
        assert_eq!(m.cv.len(), 33 * 33 + 4 * 33 - 4);
        assert_eq!(m.ci.len(), (32 * 32 + 4 * 33 - 4) * 6);
        assert_eq!(ag.tuv.len(), m.cv.len());
        assert_eq!(m.cc.len(), m.cv.len());
        assert!(m.cv.iter().all(|p| p.iter().all(|x| x.is_finite())));
        let mut achou = false;
        for f in 0..6 {
            for cx in 0..8 {
                for cy in 0..8 {
                    gerar_chunk_n(&mut m, &mut ag, f, cx, cy, 17);
                    if !ag.v.is_empty() {
                        achou = true;
                        assert_eq!(ag.v.len(), 17 * 17);
                        assert_eq!(ag.wuv.len(), 17 * 17);
                        assert!(!ag.i.is_empty() && ag.i.len() % 3 == 0);
                    }
                }
            }
        }
        assert!(achou);
    }

    #[test]
    fn remover_e_raio() {
        let mut m = Mundo::novo(5);
        m.temp = 15.0;
        m.agua = 0.5;
        let d = norm([0.2, 0.9, 0.1]);
        for _ in 0..20 {
            m.semear(d, 1);
        }
        let r = raio_em(&m, d);
        assert!(r >= RAIO - AMP - 0.01 && r <= RAIO + AMP + 0.01);
        let h = altura_em(&m, d);
        assert!((-1.0..=1.0).contains(&h));
        let tinha = m.ents.len();
        let rem = remover(&mut m, d, 5.0);
        assert_eq!(m.ents.len() + rem as usize, tinha);
    }
}
