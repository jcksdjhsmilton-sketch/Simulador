//! Relevo com fundo do mar visível, água translúcida, resolução variável (LOD)
//! e saias anti-fresta entre chunks de resoluções diferentes.

use crate::sim::{chunk_dir, value_noise, Mundo, AMP, CAP, G, RAIO, V3};

#[derive(Default)]
pub struct Agua {
    pub v: Vec<V3>,
    pub n: Vec<V3>,
    pub c: Vec<V3>,
    pub i: Vec<i32>,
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
fn lerp3(a: V3, b: V3, t: f32) -> V3 {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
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

/// cor do leito do mar (a água translúcida fica por cima)
fn cor_fundo(m: &Mundo, h: f32, s: f32, d: V3) -> V3 {
    let prof = ((s - h) * 1.2).clamp(0.0, 1.0);
    let var = value_noise(m.nseed ^ 0xA5A5, [d[0] * 70.0, d[1] * 70.0, d[2] * 70.0]) * 0.05;
    let c = lerp3([0.80, 0.74, 0.52], [0.14, 0.19, 0.24], prof);
    [
        (c[0] + var).clamp(0.0, 1.0),
        (c[1] + var).clamp(0.0, 1.0),
        (c[2] + var).clamp(0.0, 1.0),
    ]
}

/// raio do mundo na direção d (terra ou superfície da água)
pub fn raio_em(m: &Mundo, d: V3) -> f32 {
    let d = norm(d);
    RAIO + m.altura(d).max(m.nivel_mar()) * AMP
}

/// Gera o chunk com n x n vértices. Terreno completo (inclui o leito do mar)
/// em m.cv/cn/cc/ci e a superfície da água em ag.
/// Cor da água: r = (profundidade + 0.5) / 2, g = 1 se gelo.
pub fn gerar_chunk_n(m: &mut Mundo, ag: &mut Agua, face: i32, cx: i32, cy: i32, n: usize) {
    let n = n.clamp(5, 65);
    let b = n + 2;
    let s = m.nivel_mar();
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
    ag.c.clear();
    ag.i.clear();
    let quente = m.temp > 150.0;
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
            let lt = m.temp_local(m.temp, d[1]);
            let c = if !quente && h < s && lt >= -2.0 {
                cor_fundo(m, h, s, d)
            } else {
                m.cor(h, s, d)
            };
            m.cv.push(pos[k]);
            m.cn.push(nr);
            m.cc.push(c);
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
        let dn = norm(p);
        m.cv.push(sub(p, mul(dn, 1.0)));
        m.cn.push(nn);
        m.cc.push(cc);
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

    // superfície da água (só se este chunk tem mar)
    if !quente && hmin < s + 0.15 {
        let wr = RAIO + s * AMP;
        for j in 1..=n {
            for i in 1..=n {
                let k = j * b + i;
                let d = dirs[k];
                let depth = s - hs[k];
                let gelo = if m.temp_local(m.temp, d[1]) < -2.0 { 1.0 } else { 0.0 };
                ag.v.push(mul(d, wr));
                ag.n.push(d);
                ag.c.push([((depth + 0.5) / 2.0).clamp(0.0, 1.0), gelo, 0.0]);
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
        m.temp = 15.0;
        m.agua = 0.9;
        let mut ag = Agua::default();
        gerar_chunk_n(&mut m, &mut ag, 2, 3, 4, 33);
        assert_eq!(m.cv.len(), 33 * 33 + 4 * 33 - 4);
        assert_eq!(m.ci.len(), (32 * 32 + 4 * 33 - 4) * 6);
        assert!(m.cv.iter().all(|p| p.iter().all(|x| x.is_finite())));
        let mut achou = false;
        for f in 0..6 {
            for cx in 0..8 {
                for cy in 0..8 {
                    gerar_chunk_n(&mut m, &mut ag, f, cx, cy, 17);
                    if !ag.v.is_empty() {
                        achou = true;
                        assert_eq!(ag.v.len(), 17 * 17);
                        assert_eq!(ag.c.len(), 17 * 17);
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
        let tinha = m.ents.len();
        let rem = remover(&mut m, d, 5.0);
        assert_eq!(m.ents.len() + rem as usize, tinha);
    }
}
