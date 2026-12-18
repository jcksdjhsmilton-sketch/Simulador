//! Catálogo de possibilidades (o "sabor" da aleatoriedade).
//! Aleatoriedade real, mas sorteada dentro de uma lista enorme (~480 entradas) de coisas
//! que podem existir: rochas, líquidos, atmosferas, pigmentos, formas de planta e de animal,
//! coberturas e eventos. Rust puro, sem Godot: é usado pelas DLLs core, micro e genesis.
use std::sync::OnceLock;

pub const C_ROCHA: u8 = 0;
pub const C_LIQUIDO: u8 = 1;
pub const C_ATMOS: u8 = 2;
pub const C_PIGMENTO: u8 = 3;
pub const C_PLANTA: u8 = 4;
pub const C_ANIMAL: u8 = 5;
pub const C_COBERTURA: u8 = 6;
pub const C_EVENTO: u8 = 7;
pub const N_CAT: usize = 8;
pub const PLANOS: usize = 12;
pub const LOCS: usize = 7;

pub const NOMES_CAT: [&str; N_CAT] = [
    "rochas", "líquidos", "atmosferas", "pigmentos", "plantas", "animais", "coberturas", "eventos",
];
pub const NOMES_LOC: [&str; LOCS] = ["nada", "anda", "rasteja", "voa", "salta", "flutua", "escava"];

#[derive(Clone, Debug)]
pub struct Item {
    pub id: u16,
    pub cat: u8,
    pub nome: String,
    pub cor: [f32; 3],
    pub tmin: f32,
    pub tmax: f32,
    pub peso: f32,
    /// rocha: dureza | líquido: fator de vida | planta/animal: fator de tamanho | evento: delta de temperatura
    pub a: f32,
    /// planta/animal: fator de altura | evento: delta do nível de líquido
    pub b: f32,
    /// planta: brilho | evento: mortalidade (0..1)
    pub c: f32,
    /// animal: índice da locomoção
    pub tag: u8,
}

pub struct Catalogo {
    pub itens: Vec<Item>,
    pub ini: [usize; N_CAT + 1],
}

fn cl(c: [f32; 3]) -> [f32; 3] {
    [c[0].clamp(0.0, 1.0), c[1].clamp(0.0, 1.0), c[2].clamp(0.0, 1.0)]
}
fn mul3(c: [f32; 3], k: [f32; 3]) -> [f32; 3] {
    cl([c[0] * k[0], c[1] * k[1], c[2] * k[2]])
}

#[allow(clippy::too_many_arguments)]
fn add(v: &mut Vec<Item>, cat: u8, nome: String, cor: [f32; 3], tmin: f32, tmax: f32, peso: f32, a: f32, b: f32, c: f32, tag: u8) {
    let id = v.len() as u16;
    v.push(Item { id, cat, nome, cor, tmin, tmax, peso, a, b, c, tag });
}

fn construir() -> Catalogo {
    let mut v: Vec<Item> = Vec::new();
    let mut ini = [0usize; N_CAT + 1];

    // ---- rochas: 25 minerais x 6 tons = 150 ----
    ini[0] = v.len();
    let rochas: &[(&str, [f32; 3], f32)] = &[
        ("basalto", [0.22, 0.22, 0.24], 0.8),
        ("granito", [0.62, 0.56, 0.52], 0.7),
        ("arenito", [0.78, 0.62, 0.42], 0.4),
        ("calcário", [0.85, 0.82, 0.74], 0.3),
        ("obsidiana", [0.08, 0.08, 0.10], 0.9),
        ("quartzito", [0.86, 0.84, 0.82], 0.9),
        ("gabro", [0.30, 0.32, 0.30], 0.8),
        ("andesito", [0.45, 0.43, 0.45], 0.6),
        ("riolito", [0.72, 0.55, 0.50], 0.6),
        ("xisto", [0.40, 0.42, 0.38], 0.5),
        ("gnaisse", [0.55, 0.52, 0.55], 0.7),
        ("mármore", [0.92, 0.92, 0.90], 0.4),
        ("ardósia", [0.30, 0.33, 0.38], 0.5),
        ("dolomita", [0.80, 0.76, 0.70], 0.4),
        ("evaporito", [0.95, 0.93, 0.88], 0.2),
        ("ferro bandado", [0.45, 0.22, 0.18], 0.7),
        ("kimberlito", [0.30, 0.35, 0.28], 0.8),
        ("pedra-pomes", [0.85, 0.83, 0.78], 0.1),
        ("laterita", [0.70, 0.30, 0.18], 0.3),
        ("jaspe", [0.65, 0.25, 0.20], 0.8),
        ("argilito", [0.55, 0.45, 0.38], 0.2),
        ("conglomerado", [0.60, 0.50, 0.42], 0.4),
        ("brecha", [0.50, 0.42, 0.40], 0.5),
        ("tufo", [0.68, 0.62, 0.50], 0.3),
        ("peridotito", [0.35, 0.45, 0.25], 0.8),
    ];
    let tons: &[(&str, [f32; 3])] = &[
        ("escuro", [0.6, 0.6, 0.6]),
        ("claro", [1.25, 1.25, 1.25]),
        ("avermelhado", [1.2, 0.85, 0.8]),
        ("amarelado", [1.15, 1.1, 0.8]),
        ("esverdeado", [0.85, 1.1, 0.85]),
        ("azulado", [0.85, 0.9, 1.2]),
    ];
    for r in rochas.iter() {
        for t in tons.iter() {
            add(&mut v, C_ROCHA, format!("{} {}", r.0, t.0), mul3(r.1, t.1), 0.0, 0.0, 1.0, r.2, 0.0, 0.0, 0);
        }
    }

    // ---- líquidos de superfície: 15 x 3 = 45 ----
    ini[1] = v.len();
    let liqs: &[(&str, f32, f32, [f32; 3], f32, f32)] = &[
        ("água", 0.0, 100.0, [0.12, 0.38, 0.72], 1.0, 10.0),
        ("amônia", -77.0, -33.0, [0.55, 0.70, 0.80], 0.5, 1.0),
        ("metano", -182.0, -161.0, [0.45, 0.55, 0.35], 0.3, 1.0),
        ("etano", -183.0, -89.0, [0.70, 0.60, 0.35], 0.3, 1.0),
        ("ácido sulfúrico", 10.0, 337.0, [0.85, 0.80, 0.35], 0.25, 1.0),
        ("salmoura", -20.0, 110.0, [0.20, 0.45, 0.55], 0.7, 2.0),
        ("nitrogênio líquido", -210.0, -196.0, [0.80, 0.85, 0.90], 0.05, 0.5),
        ("hidrocarbonetos", -90.0, 120.0, [0.25, 0.20, 0.10], 0.35, 1.5),
        ("álcool", -114.0, 78.0, [0.70, 0.80, 0.85], 0.4, 1.0),
        ("dióxido de carbono líquido", -56.0, 31.0, [0.75, 0.80, 0.80], 0.1, 0.5),
        ("enxofre fundido", 115.0, 445.0, [0.90, 0.55, 0.10], 0.1, 0.8),
        ("lava", 700.0, 1500.0, [1.0, 0.35, 0.05], 0.0, 0.8),
        ("glicol", -13.0, 197.0, [0.60, 0.85, 0.70], 0.4, 0.8),
        ("ácido clorídrico", -27.0, 108.0, [0.75, 0.90, 0.40], 0.15, 0.8),
        ("óleo pesado", -10.0, 300.0, [0.12, 0.09, 0.06], 0.3, 1.0),
    ];
    let lvars: &[(&str, [f32; 3])] = &[
        ("clara", [1.15, 1.15, 1.1]),
        ("turva", [0.95, 0.90, 0.70]),
        ("profunda", [0.70, 0.75, 0.80]),
    ];
    for l in liqs.iter() {
        for q in lvars.iter() {
            add(&mut v, C_LIQUIDO, format!("{} ({})", l.0, q.0), mul3(l.3, q.1), l.1, l.2, l.5, l.4, 0.0, 0.0, 0);
        }
    }

    // ---- atmosferas: 10 cores x 3 densidades = 30 ----
    ini[2] = v.len();
    let atm: &[(&str, [f32; 3])] = &[
        ("azul", [0.35, 0.55, 0.95]),
        ("alaranjada", [0.95, 0.60, 0.30]),
        ("avermelhada", [0.85, 0.30, 0.25]),
        ("esverdeada", [0.50, 0.80, 0.50]),
        ("amarelada", [0.90, 0.85, 0.45]),
        ("lilás", [0.70, 0.55, 0.85]),
        ("cinzenta", [0.60, 0.62, 0.66]),
        ("rosada", [0.95, 0.65, 0.75]),
        ("marrom", [0.55, 0.40, 0.28]),
        ("turquesa", [0.30, 0.80, 0.80]),
    ];
    let dens: &[(&str, f32)] = &[("rarefeita", 0.5), ("média", 1.0), ("densa", 1.6)];
    for a in atm.iter() {
        for d in dens.iter() {
            add(&mut v, C_ATMOS, format!("atmosfera {} {}", a.0, d.0), a.1, 0.0, 0.0, 1.0, d.1, 0.0, 0.0, 0);
        }
    }

    // ---- pigmentos da vida que usa luz: 14 x 3 = 42 ----
    ini[3] = v.len();
    let pigs: &[(&str, [f32; 3], f32)] = &[
        ("clorofila verde", [0.20, 0.52, 0.17], 6.0),
        ("bacterioclorofila roxa", [0.45, 0.20, 0.55], 1.0),
        ("retinal púrpura", [0.55, 0.15, 0.45], 1.0),
        ("ficoeritrina vermelha", [0.70, 0.15, 0.15], 1.0),
        ("carotenoide laranja", [0.85, 0.45, 0.10], 1.0),
        ("xantofila amarela", [0.80, 0.70, 0.15], 1.0),
        ("melanina negra", [0.10, 0.10, 0.12], 1.0),
        ("ficocianina azul", [0.20, 0.35, 0.70], 1.0),
        ("flavonoide branco", [0.90, 0.90, 0.85], 0.6),
        ("antocianina vinho", [0.45, 0.10, 0.25], 1.0),
        ("clorofila azul-esverdeada", [0.10, 0.50, 0.45], 1.5),
        ("bacterioclorofila marrom", [0.45, 0.32, 0.15], 1.0),
        ("pigmento prateado", [0.70, 0.72, 0.78], 0.7),
        ("pigmento cobre", [0.70, 0.40, 0.25], 0.8),
    ];
    let ints: &[(&str, [f32; 3])] = &[
        ("fraca", [1.2, 1.2, 1.2]),
        ("normal", [1.0, 1.0, 1.0]),
        ("intensa", [0.8, 0.8, 0.8]),
    ];
    for p in pigs.iter() {
        for q in ints.iter() {
            add(&mut v, C_PIGMENTO, format!("{} ({})", p.0, q.0), mul3(p.1, q.1), 0.0, 0.0, p.2, 0.0, 0.0, 0.0, 0);
        }
    }

    // ---- formas de planta: 16 x 3 portes = 48 ----
    ini[4] = v.len();
    let pls: &[(&str, f32, f32, f32)] = &[
        ("rasteira", 1.2, 0.6, 1.0),
        ("moita", 1.0, 1.0, 0.95),
        ("erva alta", 0.8, 1.5, 1.05),
        ("fita", 0.7, 1.4, 1.1),
        ("esfera", 1.0, 1.0, 0.9),
        ("tubo", 0.7, 1.8, 1.0),
        ("leque", 1.1, 1.2, 1.0),
        ("espiral", 0.9, 1.3, 0.95),
        ("roseta", 1.2, 0.7, 1.05),
        ("cogumelo gigante", 1.0, 1.6, 0.85),
        ("musgo", 1.4, 0.4, 0.9),
        ("líquen", 1.3, 0.4, 1.1),
        ("trepadeira", 0.9, 1.3, 0.9),
        ("cacto", 0.9, 1.2, 1.0),
        ("junco", 0.6, 1.7, 1.0),
        ("bulbo", 1.0, 0.9, 1.1),
    ];
    let portes: &[(&str, f32)] = &[("pequena", 0.7), ("média", 1.0), ("grande", 1.4)];
    for p in pls.iter() {
        for q in portes.iter() {
            add(&mut v, C_PLANTA, format!("{} {}", p.0, q.0), [0.3, 0.6, 0.3], 0.0, 0.0, 1.0, p.1 * q.1, p.2, p.3, 0);
        }
    }

    // ---- planos corporais de animal: 12 planos x 7 locomoções = 84 ----
    ini[5] = v.len();
    let planos: &[(&str, f32, f32, [f32; 3])] = &[
        ("radial", 1.0, 0.6, [0.90, 0.50, 0.45]),
        ("bilateral", 1.0, 0.9, [0.90, 0.75, 0.35]),
        ("segmentado", 1.1, 0.5, [0.60, 0.45, 0.30]),
        ("esférico", 0.9, 1.0, [0.85, 0.55, 0.75]),
        ("tentacular", 1.2, 0.7, [0.55, 0.40, 0.80]),
        ("achatado", 1.2, 0.3, [0.40, 0.60, 0.55]),
        ("tubular", 1.1, 0.5, [0.80, 0.80, 0.50]),
        ("colonial", 1.3, 0.6, [0.50, 0.75, 0.65]),
        ("alongado", 1.4, 0.5, [0.35, 0.55, 0.80]),
        ("em disco", 1.1, 0.35, [0.80, 0.65, 0.50]),
        ("ramificado", 1.2, 0.8, [0.70, 0.35, 0.50]),
        ("poliédrico", 1.0, 1.0, [0.55, 0.55, 0.60]),
    ];
    let loc_tint: [[f32; 3]; LOCS] = [
        [0.85, 0.95, 1.2],
        [1.0, 1.0, 1.0],
        [0.9, 0.85, 0.7],
        [1.15, 1.1, 1.1],
        [1.1, 1.0, 0.8],
        [1.2, 1.15, 1.2],
        [0.7, 0.6, 0.5],
    ];
    for p in planos.iter() {
        for (li, lt) in loc_tint.iter().enumerate() {
            add(&mut v, C_ANIMAL, format!("{} que {}", p.0, NOMES_LOC[li]), mul3(p.3, *lt), 0.0, 0.0, 1.0, p.1, p.2, 0.0, li as u8);
        }
    }

    // ---- coberturas: 8 x 3 = 24 ----
    ini[6] = v.len();
    let cobs: &[(&str, [f32; 3])] = &[
        ("escamas", [0.40, 0.60, 0.50]),
        ("pelos", [0.60, 0.45, 0.30]),
        ("casca", [0.50, 0.40, 0.30]),
        ("gelatina", [0.70, 0.85, 0.90]),
        ("quitina", [0.30, 0.25, 0.20]),
        ("pele nua", [0.90, 0.70, 0.60]),
        ("espinhos", [0.50, 0.50, 0.35]),
        ("lodo", [0.40, 0.45, 0.20]),
    ];
    let cdens: &[(&str, f32)] = &[("rala", 0.5), ("normal", 1.0), ("densa", 1.6)];
    for c in cobs.iter() {
        for d in cdens.iter() {
            add(&mut v, C_COBERTURA, format!("{} {}", c.0, d.0), c.1, 0.0, 0.0, 1.0, d.1, 0.0, 0.0, 0);
        }
    }

    // ---- eventos: 15 tipos x 4 magnitudes = 60 ----
    ini[7] = v.len();
    let evs: &[(&str, f32, f32, f32)] = &[
        ("impacto de asteroide", 15.0, -0.05, 0.35),
        ("erupção supervulcânica", -20.0, -0.02, 0.45),
        ("glaciação global", -35.0, -0.10, 0.30),
        ("efeito estufa descontrolado", 30.0, -0.08, 0.25),
        ("explosão solar", 10.0, -0.03, 0.20),
        ("tempestade de poeira", -8.0, -0.01, 0.10),
        ("degelo súbito", 8.0, 0.10, 0.10),
        ("oceano ácido", 0.0, 0.0, 0.30),
        ("queda de cometa de água", -3.0, 0.12, 0.15),
        ("onda de radiação", 0.0, 0.0, 0.40),
        ("deriva continental", 0.0, 0.0, 0.05),
        ("chuva de meteoros", 2.0, 0.0, 0.05),
        ("estiagem longa", 5.0, -0.06, 0.15),
        ("era de chuvas", -4.0, 0.08, 0.05),
        ("nuvem negra", -12.0, 0.0, 0.20),
    ];
    let mags: &[(&str, f32, f32)] = &[("pequeno", 0.15, 6.0), ("médio", 0.45, 3.0), ("grande", 1.0, 1.2), ("extremo", 2.0, 0.3)];
    for e in evs.iter() {
        for m in mags.iter() {
            add(&mut v, C_EVENTO, format!("{} {}", e.0, m.0), [0.9, 0.4, 0.2], 0.0, 0.0, m.2, e.1 * m.1, e.2 * m.1, (e.3 * m.1).min(0.95), 0);
        }
    }
    ini[8] = v.len();
    Catalogo { itens: v, ini }
}

static CAT: OnceLock<Catalogo> = OnceLock::new();

pub fn cat() -> &'static Catalogo {
    CAT.get_or_init(construir)
}
pub fn total() -> usize {
    cat().itens.len()
}
pub fn item(id: u16) -> &'static Item {
    let c = cat();
    &c.itens[(id as usize).min(c.itens.len() - 1)]
}
pub fn faixa(cat_: u8) -> (usize, usize) {
    let c = cat();
    let i = (cat_ as usize).min(N_CAT - 1);
    (c.ini[i], c.ini[i + 1])
}
pub fn contar(cat_: u8) -> usize {
    let (a, b) = faixa(cat_);
    b - a
}
pub fn achar_por_nome(nome: &str) -> Option<&'static Item> {
    cat().itens.iter().find(|i| i.nome == nome)
}

/// Sorteio ponderado dentro de uma categoria. `u` é um número uniforme em [0,1) dado por quem chama;
/// `f` devolve o fator de compatibilidade (1 = normal, perto de 0 = quase impossível).
pub fn escolher<F: Fn(&Item) -> f32>(cat_: u8, u: f32, f: F) -> &'static Item {
    let (a, b) = faixa(cat_);
    let c = cat();
    let sl = &c.itens[a..b];
    let mut tot = 0.0f32;
    for it in sl.iter() {
        tot += it.peso * f(it).max(0.0) + 0.0005 * it.peso;
    }
    let mut x = u.clamp(0.0, 0.999_999) * tot;
    for it in sl.iter() {
        let w = it.peso * f(it).max(0.0) + 0.0005 * it.peso;
        if x < w {
            return it;
        }
        x -= w;
    }
    &sl[sl.len() - 1]
}

/// forma de animal compatível com a variante (0 terrestre, 1 aquático, 2 outro mundo)
pub fn forma_animal(u: f32, var: u8) -> u16 {
    escolher(C_ANIMAL, u, move |it| match var {
        1 => {
            if it.tag == 0 {
                1.0
            } else {
                0.02
            }
        }
        0 => {
            if it.tag == 0 {
                0.02
            } else if it.tag == 5 {
                0.3
            } else {
                1.0
            }
        }
        _ => 1.0,
    })
    .id
}

pub fn forma_planta(u: f32) -> u16 {
    escolher(C_PLANTA, u, |_| 1.0).id
}

/// evolução animal -> animal: muda o plano corporal OU a locomoção, nunca os dois de uma vez
pub fn forma_vizinha(forma: u16, u1: f32, u2: f32) -> u16 {
    let (a, b) = faixa(C_ANIMAL);
    let idx = (forma as usize).saturating_sub(a).min(b - a - 1);
    let plano = idx / LOCS;
    let loc = idx % LOCS;
    let (np, nl) = if u1 < 0.5 {
        let passo: i32 = if u2 < 0.5 { -1 } else { 1 };
        ((plano as i32 + passo).rem_euclid(PLANOS as i32) as usize, loc)
    } else {
        (plano, (loc + 1 + (u2 * 6.0) as usize) % LOCS)
    };
    (a + np * LOCS + nl) as u16
}

// ---------- sabor do planeta ----------
struct Rn(u64);
impl Rn {
    fn novo(seed: u64, salt: u64) -> Rn {
        let mut r = Rn((seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt.wrapping_mul(0xD1B5_4A32_D192_ED03)) | 1);
        for _ in 0..4 {
            r.u();
        }
        r
    }
    fn u(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn f(&mut self) -> f32 {
        ((self.u() >> 40) as f32) / 16_777_216.0
    }
}

#[derive(Clone, Debug)]
pub struct Sabor {
    pub rocha_nome: [String; 4],
    pub rocha_cor: [[f32; 3]; 4],
    pub liquido: u16,
    pub liq_nome: String,
    pub liq_cor: [f32; 3],
    pub liq_tmin: f32,
    pub liq_tmax: f32,
    pub liq_vida: f32,
    /// temperatura central e largura em que a vida desse planeta prospera
    pub tc: f32,
    pub tw: f32,
    pub pigmento: u16,
    pub pig_nome: String,
    pub pig_cor: [f32; 3],
    pub atmos_nome: String,
    pub atmos_cor: [f32; 3],
    pub amax: f32,
    pub k_tau: f32,
    pub k_vida: f32,
    pub taxa_evento: f32,
}

fn montar(rs: [u16; 4], liq: &Item, pig: &Item, atm: &Item, amax: f32, k_tau: f32, k_vida: f32, taxa: f32) -> Sabor {
    let span = (liq.tmax - liq.tmin).max(1.0);
    Sabor {
        rocha_nome: [
            item(rs[0]).nome.clone(),
            item(rs[1]).nome.clone(),
            item(rs[2]).nome.clone(),
            item(rs[3]).nome.clone(),
        ],
        rocha_cor: [item(rs[0]).cor, item(rs[1]).cor, item(rs[2]).cor, item(rs[3]).cor],
        liquido: liq.id,
        liq_nome: liq.nome.clone(),
        liq_cor: liq.cor,
        liq_tmin: liq.tmin,
        liq_tmax: liq.tmax,
        liq_vida: liq.a,
        tc: liq.tmin + span * 0.25,
        tw: 35.0 * (span / 100.0).max(0.1).sqrt(),
        pigmento: pig.id,
        pig_nome: pig.nome.clone(),
        pig_cor: pig.cor,
        atmos_nome: atm.nome.clone(),
        atmos_cor: atm.cor,
        amax,
        k_tau,
        k_vida,
        taxa_evento: taxa,
    }
}

impl Sabor {
    /// sorteio determinístico por seed. `temp_alvo` = temperatura de equilíbrio do planeta:
    /// líquidos que ficam líquidos nela são bem mais prováveis (ordem), mas nunca garantidos.
    pub fn sortear(seed: u64, temp_alvo: f32) -> Sabor {
        let mut r = Rn::novo(seed, 0xC47A);
        let mut rs = [0u16; 4];
        for k in 0..4 {
            let mut id = escolher(C_ROCHA, r.f(), |_| 1.0).id;
            for _ in 0..20 {
                if !rs[..k].contains(&id) {
                    break;
                }
                id = escolher(C_ROCHA, r.f(), |_| 1.0).id;
            }
            rs[k] = id;
        }
        let liq = escolher(C_LIQUIDO, r.f(), |it| {
            if temp_alvo >= it.tmin && temp_alvo <= it.tmax {
                1.0
            } else {
                let dist = if temp_alvo < it.tmin { it.tmin - temp_alvo } else { temp_alvo - it.tmax };
                if dist < 60.0 {
                    0.12
                } else {
                    0.015
                }
            }
        });
        let pig = escolher(C_PIGMENTO, r.f(), |_| 1.0);
        let atm = escolher(C_ATMOS, r.f(), |_| 1.0);
        let u = r.f();
        let amax = if u < 0.12 { r.f() * 0.06 } else { 0.12 + 0.83 * r.f().powf(0.8) };
        let l5 = 5.0f32.ln();
        let l02 = 0.2f32.ln();
        let k_tau = (l02 + r.f() * (l5 - l02)).exp();
        let k_vida = (0.15f32.ln() + r.f() * (6.0f32.ln() - 0.15f32.ln())).exp();
        let taxa = 0.8 + 9.0 * r.f();
        montar(rs, liq, pig, atm, amax, k_tau, k_vida, taxa)
    }

    /// planeta "de livro": água, clorofila verde, rochas comuns (usado nos testes)
    pub fn padrao() -> Sabor {
        let n = |s: &str| achar_por_nome(s).map(|i| i.id).unwrap_or(0);
        let rs = [n("basalto escuro"), n("granito claro"), n("arenito amarelado"), n("calcário claro")];
        let liq = achar_por_nome("água (clara)").unwrap_or_else(|| item(0));
        let pig = achar_por_nome("clorofila verde (normal)").unwrap_or_else(|| item(0));
        let atm = achar_por_nome("atmosfera azul média").unwrap_or_else(|| item(0));
        montar(rs, liq, pig, atm, 0.6, 1.0, 1.0, 3.0)
    }

    pub fn resumo(&self) -> String {
        format!(
            "Líquido: {} ({:.0} a {:.0} C)\nPigmento da vida: {}\n{}\nRochas: {}, {}, {}, {}",
            self.liq_nome, self.liq_tmin, self.liq_tmax, self.pig_nome, self.atmos_nome,
            self.rocha_nome[0], self.rocha_nome[1], self.rocha_nome[2], self.rocha_nome[3]
        )
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tamanho_do_catalogo() {
        let n = total();
        assert!(n >= 400 && n <= 520, "total={}", n);
        let mut soma = 0;
        for c in 0..N_CAT as u8 {
            soma += contar(c);
        }
        assert_eq!(soma, n);
        assert_eq!(contar(C_ANIMAL), PLANOS * LOCS);
    }

    #[test]
    fn nomes_unicos() {
        let c = cat();
        let mut v: Vec<&str> = c.itens.iter().map(|i| i.nome.as_str()).collect();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), c.itens.len());
    }

    #[test]
    fn sabor_deterministico_e_variado() {
        let a = Sabor::sortear(42, 20.0);
        let b = Sabor::sortear(42, 20.0);
        assert_eq!(a.liq_nome, b.liq_nome);
        assert_eq!(a.rocha_nome, b.rocha_nome);
        let mut liq = std::collections::HashSet::new();
        let mut pig = std::collections::HashSet::new();
        for s in 0..80u64 {
            let x = Sabor::sortear(s, 20.0);
            liq.insert(x.liquido);
            pig.insert(x.pigmento);
            assert!(x.amax >= 0.0 && x.amax <= 1.0);
        }
        assert!(liq.len() >= 4, "liquidos={}", liq.len());
        assert!(pig.len() >= 10, "pigmentos={}", pig.len());
    }

    #[test]
    fn formas_coerentes() {
        let (a, b) = faixa(C_ANIMAL);
        for k in 0..50 {
            let u = k as f32 / 50.0;
            let f = forma_animal(u, 1);
            assert!((f as usize) >= a && (f as usize) < b);
            let g = forma_vizinha(f, u, 1.0 - u);
            assert!((g as usize) >= a && (g as usize) < b);
            assert_ne!(f, g);
        }
        assert_eq!(item(forma_animal(0.3, 1)).tag, 0);
    }

    #[test]
    fn padrao_e_agua() {
        let s = Sabor::padrao();
        assert!(s.liq_nome.starts_with("água"));
        assert!(s.liq_tmax == 100.0);
    }
}
