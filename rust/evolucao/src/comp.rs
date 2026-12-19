//! Os 11 componentes celulares (organelas) e a endossimbiose:
//! quando uma célula come outra, ela pode NÃO digerir e ganhar algo novo dentro de si.

use crate::gene::*;

pub const N_COMP: usize = 11;
pub const K_NUCLEO: u16 = 1 << 0;
pub const K_PAREDE: u16 = 1 << 1;
pub const K_MATRIZ: u16 = 1 << 2;
pub const K_ADESAO: u16 = 1 << 3;
pub const K_CLORO: u16 = 1 << 4;
pub const K_MITO: u16 = 1 << 5;
pub const K_FLAGELO: u16 = 1 << 6;
pub const K_CILIOS: u16 = 1 << 7;
pub const K_LUZREC: u16 = 1 << 8;
pub const K_VESIC: u16 = 1 << 9;
pub const K_AGUA: u16 = 1 << 10;

pub const NOMES_COMP: [&str; N_COMP] = [
    "Núcleo",
    "Parede Celular",
    "Matriz Extracelular",
    "Moléculas de Adesão",
    "Cloroplastos",
    "Mitocôndrias",
    "Flagelo",
    "Cílios",
    "Receptores de Luz",
    "Vesículas Secretórias",
    "Armazenamento de Água",
];

/// cor usada para desenhar cada componente dentro da célula
pub const COR_COMP: [[f32; 3]; N_COMP] = [
    [0.30, 0.20, 0.35],
    [0.55, 0.62, 0.45],
    [0.95, 0.90, 0.60],
    [0.95, 0.55, 0.15],
    [0.20, 0.70, 0.25],
    [0.90, 0.35, 0.20],
    [1.00, 1.00, 1.00],
    [0.55, 0.90, 0.95],
    [0.95, 0.15, 0.20],
    [0.90, 0.75, 0.90],
    [0.60, 0.80, 1.00],
];

/// classes de solvente (o líquido do planeta). A bioquímica de uma linhagem nasce ligada à classe
/// do líquido em que ela surgiu: nada de célula de ácido virar célula de água sem nunca ter sentido água.
pub const SV_POLAR: u8 = 0; // água, amônia, salmoura, álcool, glicol
pub const SV_ACIDO: u8 = 1; // ácido sulfúrico, ácido clorídrico
pub const SV_APOLAR: u8 = 2; // metano, etano, hidrocarbonetos, óleo, nitrogênio, CO2 líquido
pub const SV_FUNDIDO: u8 = 3; // lava, enxofre fundido
pub const NOMES_SOLV: [&str; 4] = ["polar", "ácido", "apolar", "fundido"];

pub fn classe_solvente(liquido: &str) -> u8 {
    let l = liquido;
    if l.starts_with("ácido") {
        SV_ACIDO
    } else if l.starts_with("metano")
        || l.starts_with("etano")
        || l.starts_with("hidrocarbonetos")
        || l.starts_with("nitrogênio")
        || l.starts_with("dióxido")
        || l.starts_with("óleo")
    {
        SV_APOLAR
    } else if l.starts_with("lava") || l.starts_with("enxofre") {
        SV_FUNDIDO
    } else {
        SV_POLAR
    }
}

pub fn nome_comp(i: usize, solv: u8) -> String {
    let i = i.min(N_COMP - 1);
    if i == 10 {
        let liq = match solv {
            SV_POLAR => "Água",
            SV_ACIDO => "Ácido",
            SV_APOLAR => "Solvente",
            _ => "Magma",
        };
        return format!("Armazenamento de {}", liq);
    }
    NOMES_COMP[i].to_string()
}

pub fn lista_comp(mask: u16, solv: u8) -> String {
    let mut s = String::new();
    for i in 0..N_COMP {
        if (mask >> i) & 1 == 1 {
            if !s.is_empty() {
                s.push_str(", ");
            }
            s.push_str(&nome_comp(i, solv));
        }
    }
    if s.is_empty() {
        s.push_str("nenhum");
    }
    s
}

/// Chance relativa de cada componente virar "algo novo" dentro do predador depois que ele comeu a presa.
/// O que a presa era (genes e componentes) decide o que ela vira: presa fotossintetizante vira
/// cloroplasto, presa eficiente vira mitocôndria, presa veloz vira flagelo, e assim por diante.
/// Componentes que o predador já tem não entram.
pub fn pesos_endo(g: &[f32; NG], comp_presa: u16, comp_pred: u16) -> [f32; N_COMP] {
    let tem = |k: u16| (comp_presa & k) != 0;
    let pos = |x: f32| x.max(0.0);
    let b = |k: u16, v: f32| if (comp_presa & k) != 0 { v } else { 0.0 };
    let mut w = [0.0f32; N_COMP];
    w[0] = 0.25 + pos(g[G_INTEL] - 1.0) * 2.0 + b(K_NUCLEO, 6.0);
    w[1] = 0.25 + pos(1.0 - g[G_FRAG]) * 3.0 + b(K_PAREDE, 5.0);
    w[2] = 0.10 + pos(g[G_REGEN] - 1.0) + b(K_MATRIZ, 5.0);
    w[3] = 0.05 + pos(g[G_SOCIAL] - 1.0) * 2.5 + b(K_ADESAO, 6.0);
    w[4] = if g[G_FOTO] >= 0.25 || tem(K_CLORO) {
        0.2 + pos(g[G_FOTO] - 0.15) * 4.0 + b(K_CLORO, 6.0)
    } else {
        0.0
    };
    w[5] = 0.15 + pos(g[G_EFIC] - 1.0) * 3.0 + pos(g[G_METAB] - 1.0) * 1.5 + b(K_MITO, 5.0);
    w[6] = if g[G_VEL] >= 1.2 || tem(K_FLAGELO) {
        0.2 + pos(g[G_VEL] - 1.0) * 2.5 + b(K_FLAGELO, 5.0)
    } else {
        0.0
    };
    w[7] = 0.10 + pos(g[G_CURIO] - 1.0) * 1.5 + b(K_CILIOS, 5.0);
    w[8] = 0.05 + pos(g[G_VISAO] - 1.0) * 2.5 + b(K_LUZREC, 5.0);
    w[9] = 0.20 + pos(g[G_ESTOMAGO] - 1.0) * 2.0 + b(K_VESIC, 5.0);
    w[10] = 0.20 + pos(g[G_FOLEGO] - 1.0) * 1.5 + b(K_AGUA, 5.0);
    for (i, p) in w.iter_mut().enumerate() {
        if (comp_pred >> i) & 1 == 1 {
            *p = 0.0;
        }
    }
    w
}

/// sorteia o componente (u uniforme em [0,1)); None se não há nada novo para ganhar
pub fn sorteia_endo(w: &[f32; N_COMP], u: f32) -> Option<usize> {
    let tot: f32 = w.iter().sum();
    if tot <= 0.0 {
        return None;
    }
    let mut x = u.clamp(0.0, 0.999_999) * tot;
    for (i, p) in w.iter().enumerate() {
        if x < *p {
            return Some(i);
        }
        x -= *p;
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn solventes() {
        assert_eq!(classe_solvente("água (clara)"), SV_POLAR);
        assert_eq!(classe_solvente("amônia (turva)"), SV_POLAR);
        assert_eq!(classe_solvente("ácido sulfúrico (clara)"), SV_ACIDO);
        assert_eq!(classe_solvente("ácido clorídrico (profunda)"), SV_ACIDO);
        assert_eq!(classe_solvente("metano (clara)"), SV_APOLAR);
        assert_eq!(classe_solvente("óleo pesado (turva)"), SV_APOLAR);
        assert_eq!(classe_solvente("lava (clara)"), SV_FUNDIDO);
        assert_eq!(classe_solvente("enxofre fundido (clara)"), SV_FUNDIDO);
    }

    #[test]
    fn nomes_e_listas() {
        assert_eq!(nome_comp(10, SV_POLAR), "Armazenamento de Água");
        assert_eq!(nome_comp(10, SV_ACIDO), "Armazenamento de Ácido");
        assert_eq!(lista_comp(0, SV_POLAR), "nenhum");
        let s = lista_comp(K_NUCLEO | K_ADESAO, SV_POLAR);
        assert!(s.contains("Núcleo") && s.contains("Adesão"));
    }

    #[test]
    fn presa_decide_o_que_vira() {
        let mut g = [1.0f32; NG];
        g[G_FOTO] = 0.9;
        let w = pesos_endo(&g, K_CLORO, 0);
        assert!(w[4] > w[5] && w[4] > w[6], "cloroplasto devia dominar: {:?}", w);
        // predador que já tem cloroplasto não ganha de novo
        let w2 = pesos_endo(&g, K_CLORO, K_CLORO);
        assert_eq!(w2[4], 0.0);
        // presa sem fotossíntese nunca vira cloroplasto
        let mut g2 = [1.0f32; NG];
        g2[G_FOTO] = 0.02;
        assert_eq!(pesos_endo(&g2, 0, 0)[4], 0.0);
        assert!(sorteia_endo(&w, 0.5).is_some());
        assert!(sorteia_endo(&[0.0; N_COMP], 0.5).is_none());
    }
}
