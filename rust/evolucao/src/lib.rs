//! Listas grandes da evolução (aleatoriedade controlada):
//! componentes celulares, inovações (a "big list" de mutações), cadeias de adaptação de
//! animais, plantas e fungos, e as regras que ligam tudo (necessidade, preparação, coerência).
//! Rust puro, sem Godot: é usado pelas DLLs core (planeta) e micro (mundo microscópico).

pub mod cadeias;
pub mod inov;

pub use cadeias::*;
pub use inov::*;

/// quantidade de genes de uma célula (espelho de micro.rs; um teste lá confere os índices)
pub const NG: usize = 24;

/// índices dos genes da célula
pub mod gene {
    pub const VIDA: u8 = 0;
    pub const FOLEGO: u8 = 1;
    pub const ESTOMAGO: u8 = 2;
    pub const INTEL: u8 = 3;
    pub const VEL: u8 = 4;
    pub const TAM: u8 = 5;
    pub const METAB: u8 = 6;
    pub const EFIC: u8 = 7;
    pub const FOTO: u8 = 8;
    pub const FRAG: u8 = 9;
    pub const AGRES: u8 = 10;
    pub const SOCIAL: u8 = 11;
    pub const VISAO: u8 = 12;
    pub const FERT: u8 = 13;
    pub const LONGEV: u8 = 14;
    pub const AFIN0: u8 = 15; // 15..=19: afinidade por cada cor de molécula
    pub const TEMP: u8 = 20;
    pub const CURIO: u8 = 21;
    pub const MEDO: u8 = 22;
    pub const REGEN: u8 = 23;
}

/// índices dos status dos seres grandes (espelho de sim.rs)
pub mod stat {
    pub const VIDA: u8 = 0;
    pub const FOLEGO: u8 = 1;
    pub const ESTOMAGO: u8 = 2;
    pub const INTEL: u8 = 3;
    pub const OSSOS: u8 = 4; // fragilidade dos ossos (menor = mais forte)
    pub const VEL: u8 = 5;
    pub const TAM: u8 = 6;
    pub const VISAO: u8 = 7;
    pub const FOTO: u8 = 8;
    pub const COMPLEX: u8 = 9;
    pub const DECOMP: u8 = 10;
    pub const RCALOR: u8 = 11;
    pub const RFRIO: u8 = 12;
    pub const FERT: u8 = 13;
    pub const LONG: u8 = 14;
    pub const AGRESS: u8 = 15;
}

// ---------- reinos ----------
pub const R_ANIMAL: u8 = 0;
pub const R_PLANTA: u8 = 1;
pub const R_FUNGO: u8 = 2;
pub const R_CELULA: u8 = 3; // ainda unicelular: pode seguir qualquer caminho
pub const NOMES_REINO: [&str; 4] = ["animal", "planta", "fungo", "célula"];

/// quantas células juntas são precisas para virar um ser grande
pub fn req_celulas(reino: u8) -> u32 {
    match reino {
        R_ANIMAL => 20,
        R_PLANTA => 15,
        R_FUNGO => 12,
        _ => 0,
    }
}

// ---------- componentes celulares (a lista do jogador) ----------
pub const N_COMP: usize = 11;
pub const K_NUCLEO: u16 = 1 << 0;
pub const K_PAREDE: u16 = 1 << 1;
pub const K_MATRIZ: u16 = 1 << 2;
pub const K_ADESAO: u16 = 1 << 3;
pub const K_CLORO: u16 = 1 << 4;
pub const K_MITO: u16 = 1 << 5;
pub const K_FLAGELO: u16 = 1 << 6;
pub const K_CILIOS: u16 = 1 << 7;
pub const K_LUZ: u16 = 1 << 8;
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

/// nome do componente; o armazenamento de água vira "armazenamento de <líquido do planeta>"
pub fn nome_comp(i: usize, liquido: &str) -> String {
    let i = i.min(N_COMP - 1);
    if i == 10 && !liquido.starts_with("água") && !liquido.is_empty() {
        let curto = liquido.split(" (").next().unwrap_or(liquido);
        return format!("Armazenamento de {}", curto);
    }
    NOMES_COMP[i].to_string()
}

pub fn nomes_comp(mask: u16, liquido: &str) -> String {
    let mut v: Vec<String> = Vec::new();
    for i in 0..N_COMP {
        if mask & (1 << i) != 0 {
            v.push(nome_comp(i, liquido));
        }
    }
    if v.is_empty() {
        "nenhum".to_string()
    } else {
        v.join(", ")
    }
}

/// Uma célula comeu outra e NÃO a digeriu: o que a presa vira dentro do predador?
/// Só pode virar algo que a presa realmente era (ela já tinha o componente, ou os genes dela
/// mostram que fazia esse papel) e que o predador ainda não tem. 0 = nada (foi digerida).
pub fn escolher_endossimbionte(presa: &[f32; NG], comp_presa: u16, comp_pred: u16, u: f32) -> u16 {
    let s = |x: f32, lim: f32| -> f32 {
        if x > lim {
            (x - lim) * 4.0
        } else {
            0.0
        }
    };
    let g = |i: u8| presa[i as usize];
    let mut w = [0.0f32; N_COMP];
    w[0] = s(g(gene::INTEL), 0.95);
    w[1] = s(2.0 - g(gene::FRAG), 1.1);
    w[2] = s(g(gene::SOCIAL), 1.1);
    w[3] = s(g(gene::SOCIAL), 1.0);
    w[4] = s(g(gene::FOTO), 0.25);
    w[5] = s(g(gene::EFIC), 1.15);
    w[6] = s(g(gene::VEL), 1.2);
    w[7] = s(g(gene::CURIO), 1.4);
    w[8] = s(g(gene::VISAO), 1.3);
    w[9] = s(g(gene::ESTOMAGO), 1.2);
    w[10] = s(g(gene::LONGEV), 1.2);
    let mut tot = 0.0f32;
    for (i, wi) in w.iter_mut().enumerate() {
        let b: u16 = 1 << i;
        if comp_pred & b != 0 {
            *wi = 0.0;
        } else if comp_presa & b != 0 {
            *wi += 2.0;
        }
        tot += *wi;
    }
    if tot <= 0.0 {
        return 0;
    }
    let mut x = u.clamp(0.0, 0.999_999) * tot;
    for (i, wi) in w.iter().enumerate() {
        if x < *wi {
            return 1 << i;
        }
        x -= *wi;
    }
    0
}

// ---------- exposições (o que a linhagem já "sentiu") ----------
pub const N_EXP: usize = 8;
pub const E_LUZ: u8 = 0;
pub const E_ESCURO: u8 = 1;
pub const E_QUENTE: u8 = 2;
pub const E_FRIO: u8 = 3;
pub const E_PERIGO: u8 = 4;
pub const E_ESCASSEZ: u8 = 5;
pub const E_CORRENTE: u8 = 6;
pub const E_AR: u8 = 7;
pub const NOMES_EXP: [&str; N_EXP] = [
    "luz",
    "escuridão",
    "calor",
    "frio",
    "perigo",
    "escassez",
    "correnteza",
    "ar",
];

// ---------- classes de solvente (a química da vida depende do líquido do planeta) ----------
pub const SOLV_POLAR: u8 = 0;
pub const SOLV_ACIDO: u8 = 1;
pub const SOLV_APOLAR: u8 = 2;
pub const SOLV_FUNDIDO: u8 = 3;
pub const NOMES_SOLV: [&str; 4] = ["polar", "ácido", "apolar", "fundido"];

pub fn classe_solvente(nome: &str) -> u8 {
    let n = nome.to_lowercase();
    if n.starts_with("ácido") {
        SOLV_ACIDO
    } else if n.starts_with("metano")
        || n.starts_with("etano")
        || n.starts_with("hidrocarbonetos")
        || n.starts_with("óleo")
        || n.starts_with("nitrogênio")
        || n.starts_with("dióxido")
    {
        SOLV_APOLAR
    } else if n.starts_with("lava") || n.starts_with("enxofre") {
        SOLV_FUNDIDO
    } else {
        SOLV_POLAR
    }
}

// ---------- conjunto de inovações adquiridas (bitset em floats de 24 bits) ----------
pub const MAX_BITS: usize = 16; // 16 x 24 = 384 inovações possíveis

pub fn tem_bit(b: &[u32; MAX_BITS], id: u16) -> bool {
    let i = id as usize;
    if i >= MAX_BITS * 24 {
        return false;
    }
    (b[i / 24] >> (i % 24)) & 1 == 1
}
pub fn set_bit(b: &mut [u32; MAX_BITS], id: u16) {
    let i = id as usize;
    if i < MAX_BITS * 24 {
        b[i / 24] |= 1 << (i % 24);
    }
}
pub fn contar_bits(b: &[u32; MAX_BITS]) -> u32 {
    b.iter().map(|x| x.count_ones()).sum()
}

// ---------- o que sai do mundo microscópico para virar um ser grande ----------
pub const GRAD_LEN: usize = 4 + N_EXP + NG + 4 + MAX_BITS;

#[derive(Clone, Debug)]
pub struct Graduado {
    pub reino: u8,
    pub n: u32,
    pub comp: u16,
    pub linhagem: u32,
    pub exp: [f32; N_EXP],
    pub genes: [f32; NG],
    pub afin: [f32; 4],
    pub bits: [u32; MAX_BITS],
}

impl Graduado {
    pub fn para_floats(&self, out: &mut Vec<f32>) {
        out.push(self.reino as f32);
        out.push(self.n as f32);
        out.push(self.comp as f32);
        out.push(self.linhagem as f32);
        out.extend_from_slice(&self.exp);
        out.extend_from_slice(&self.genes);
        out.extend_from_slice(&self.afin);
        for b in self.bits.iter() {
            out.push((*b & 0x00FF_FFFF) as f32);
        }
    }

    pub fn de_floats(d: &[f32]) -> Option<Graduado> {
        if d.len() < GRAD_LEN {
            return None;
        }
        let mut g = Graduado {
            reino: (d[0] as usize).min(2) as u8,
            n: d[1].max(0.0) as u32,
            comp: (d[2].max(0.0) as u32 & 0x7FF) as u16,
            linhagem: d[3].max(0.0) as u32,
            exp: [0.0; N_EXP],
            genes: [1.0; NG],
            afin: [0.0; 4],
            bits: [0; MAX_BITS],
        };
        let mut p = 4;
        for i in 0..N_EXP {
            g.exp[i] = d[p + i];
        }
        p += N_EXP;
        for i in 0..NG {
            g.genes[i] = d[p + i];
        }
        p += NG;
        for i in 0..4 {
            g.afin[i] = d[p + i];
        }
        p += 4;
        for i in 0..MAX_BITS {
            g.bits[i] = (d[p + i].max(0.0) as u32) & 0x00FF_FFFF;
        }
        Some(g)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn graduado_vai_e_volta() {
        let mut g = Graduado {
            reino: R_PLANTA,
            n: 17,
            comp: K_CLORO | K_ADESAO,
            linhagem: 5,
            exp: [1.0; N_EXP],
            genes: [1.5; NG],
            afin: [1.0, 0.0, 0.2, 0.0],
            bits: [0; MAX_BITS],
        };
        set_bit(&mut g.bits, 3);
        set_bit(&mut g.bits, 300);
        let mut v = Vec::new();
        g.para_floats(&mut v);
        assert_eq!(v.len(), GRAD_LEN);
        let h = Graduado::de_floats(&v).unwrap();
        assert_eq!(h.reino, R_PLANTA);
        assert_eq!(h.n, 17);
        assert_eq!(h.comp, K_CLORO | K_ADESAO);
        assert!(tem_bit(&h.bits, 3) && tem_bit(&h.bits, 300) && !tem_bit(&h.bits, 4));
        assert_eq!(contar_bits(&h.bits), 2);
    }

    #[test]
    fn classes_de_solvente() {
        assert_eq!(classe_solvente("água (clara)"), SOLV_POLAR);
        assert_eq!(classe_solvente("amônia (turva)"), SOLV_POLAR);
        assert_eq!(classe_solvente("ácido sulfúrico (clara)"), SOLV_ACIDO);
        assert_eq!(classe_solvente("metano (profunda)"), SOLV_APOLAR);
        assert_eq!(classe_solvente("lava (clara)"), SOLV_FUNDIDO);
    }

    #[test]
    fn endossimbiose_so_vira_o_que_a_presa_era() {
        let mut presa = [1.0f32; NG];
        presa[gene::FOTO as usize] = 0.05;
        // presa comum, sem nada especial: nada vira organela
        for k in 0..100 {
            let u = k as f32 / 100.0;
            assert_eq!(escolher_endossimbionte(&presa, 0, 0, u), 0);
        }
        // presa fotossintetizante vira cloroplasto
        presa[gene::FOTO as usize] = 0.9;
        let mut achou = false;
        for k in 0..100 {
            let r = escolher_endossimbionte(&presa, 0, 0, k as f32 / 100.0);
            if r != 0 {
                achou = true;
                assert_eq!(r, K_CLORO);
            }
        }
        assert!(achou);
        // predador que já tem cloroplasto não ganha outro
        for k in 0..100 {
            assert_eq!(escolher_endossimbionte(&presa, 0, K_CLORO, k as f32 / 100.0), 0);
        }
        // presa que já tinha o componente passa ele adiante
        let r = escolher_endossimbionte(&[1.0; NG], K_MITO, 0, 0.5);
        assert_eq!(r, K_MITO);
    }

    #[test]
    fn nomes_de_componentes() {
        assert_eq!(nome_comp(10, "água (clara)"), "Armazenamento de Água");
        assert_eq!(nome_comp(10, "metano (turva)"), "Armazenamento de metano");
        assert_eq!(nomes_comp(0, "água (clara)"), "nenhum");
        assert!(nomes_comp(K_NUCLEO | K_FLAGELO, "água (clara)").contains("Flagelo"));
    }
}
