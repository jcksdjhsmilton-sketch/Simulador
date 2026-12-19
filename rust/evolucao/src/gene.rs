//! Índices dos 24 genes (status) da célula do mundo microscópico.

pub const NG: usize = 24;
pub const G_VIDA: usize = 0;
pub const G_FOLEGO: usize = 1;
pub const G_ESTOMAGO: usize = 2;
pub const G_INTEL: usize = 3;
pub const G_VEL: usize = 4;
pub const G_TAM: usize = 5;
pub const G_METAB: usize = 6;
pub const G_EFIC: usize = 7;
pub const G_FOTO: usize = 8;
pub const G_FRAG: usize = 9;
pub const G_AGRES: usize = 10;
pub const G_SOCIAL: usize = 11;
pub const G_VISAO: usize = 12;
pub const G_FERT: usize = 13;
pub const G_LONGEV: usize = 14;
pub const G_AFIN0: usize = 15; // 15..=19: afinidade por cada cor de molécula
pub const G_TEMP: usize = 20;
pub const G_CURIO: usize = 21;
pub const G_MEDO: usize = 22;
pub const G_REGEN: usize = 23;

pub const NOMES_GENES: [&str; NG] = [
    "Vida", "Fôlego", "Estômago", "Inteligência", "Velocidade", "Tamanho", "Metabolismo",
    "Eficiência", "Fotossíntese", "Fragilidade da membrana", "Agressividade", "Sociabilidade",
    "Visão", "Fertilidade", "Longevidade", "Afin. rosa", "Afin. amarela", "Afin. azul",
    "Afin. branca", "Afin. verde", "Tol. térmica", "Curiosidade", "Medo", "Regeneração",
];
