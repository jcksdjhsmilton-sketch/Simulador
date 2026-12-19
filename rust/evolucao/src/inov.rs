//! A "big list" das mutações: inovações que uma célula pode ganhar quando se divide.
//! Nada é livre: cada item tem requisitos (exposição, genes, componentes, solvente, reino)
//! para a evolução fazer sentido. Séries (I, II, III...) só vêm em ordem.

use crate::comp::*;
use crate::gene::*;
use crate::rng::Rng;
use std::sync::OnceLock;

/// canais de exposição: o que a linhagem já "sentiu" (em segundos de experiência)
pub const N_EXP: usize = 9;
pub const E_LUZ: usize = 0;
pub const E_ESCURO: usize = 1;
pub const E_QUENTE: usize = 2;
pub const E_FRIO: usize = 3;
pub const E_PERIGO: usize = 4;
pub const E_ESCASSEZ: usize = 5;
pub const E_CORRENTE: usize = 6;
pub const E_APERTO: usize = 7;
pub const E_AR: usize = 8;
pub const NOMES_EXP: [&str; N_EXP] = [
    "luz", "escuro", "calor", "frio", "perigo", "escassez", "correnteza", "aperto", "ar",
];

/// reinos (máscara de bits): 0 animal, 1 planta, 2 fungo; RB_CEL = ainda célula solitária
pub const RB_ANIMAL: u8 = 1;
pub const RB_PLANTA: u8 = 2;
pub const RB_FUNGO: u8 = 4;
pub const RB_CEL: u8 = 8;
pub const RB_TODOS: u8 = 15;

/// classes de solvente (máscara de bits, mesma ordem de SV_*)
pub const SB_POLAR: u8 = 1;
pub const SB_ACIDO: u8 = 2;
pub const SB_APOLAR: u8 = 4;
pub const SB_FUNDIDO: u8 = 8;
pub const SB_TODOS: u8 = 15;

pub const SEM: u16 = 0xFFFF;

pub const NOMES_CATEGORIA: [&str; 9] = [
    "Membrana e proteção",
    "Metabolismo",
    "Movimento",
    "Sensores",
    "Tolerâncias",
    "Predação e defesa",
    "Reprodução e vida",
    "Social e adesão",
    "Estruturas celulares",
];

#[derive(Clone, Debug)]
pub struct Inov {
    pub id: u16,
    pub nome: String,
    pub cat: u8,
    /// genes alterados (255 = nenhum) e quanto
    pub g1: u8,
    pub d1: f32,
    pub g2: u8,
    pub d2: f32,
    /// componente celular que concede (0 = nenhum)
    pub comp: u16,
    /// exposição exigida (255 = nenhuma) e mínimo
    pub exp: u8,
    pub exp_min: f32,
    /// gene mínimo exigido (255 = nenhum)
    pub gen: u8,
    pub gen_min: f32,
    pub req_comp: u16,
    pub proibe_comp: u16,
    /// classes de solvente em que isso faz sentido
    pub solv: u8,
    /// reinos que podem ganhar isso
    pub reino: u8,
    pub peso: f32,
    /// inovação que precisa vir antes (SEM = nenhuma)
    pub serie: u16,
}

impl Inov {
    fn novo(nome: String, cat: u8) -> Inov {
        Inov {
            id: 0,
            nome,
            cat,
            g1: 255,
            d1: 0.0,
            g2: 255,
            d2: 0.0,
            comp: 0,
            exp: 255,
            exp_min: 0.0,
            gen: 255,
            gen_min: 0.0,
            req_comp: 0,
            proibe_comp: 0,
            solv: SB_TODOS,
            reino: RB_TODOS,
            peso: 1.0,
            serie: SEM,
        }
    }
    fn g(mut self, gene: usize, d: f32) -> Inov {
        if self.g1 == 255 {
            self.g1 = gene as u8;
            self.d1 = d;
        } else {
            self.g2 = gene as u8;
            self.d2 = d;
        }
        self
    }
    fn k(mut self, comp: u16) -> Inov {
        self.comp = comp;
        self
    }
    fn ex(mut self, canal: usize, min: f32) -> Inov {
        self.exp = canal as u8;
        self.exp_min = min;
        self
    }
    fn ge(mut self, gene: usize, min: f32) -> Inov {
        self.gen = gene as u8;
        self.gen_min = min;
        self
    }
    fn rq(mut self, k: u16) -> Inov {
        self.req_comp |= k;
        self
    }
    fn sv(mut self, m: u8) -> Inov {
        self.solv = m;
        self
    }
    fn rn(mut self, m: u8) -> Inov {
        self.reino = m;
        self
    }
    fn w(mut self, p: f32) -> Inov {
        self.peso = p;
        self
    }
}

fn romano(n: usize) -> &'static str {
    const R: [&str; 10] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];
    R[n.saturating_sub(1).min(9)]
}

fn serie<F: Fn(Inov, usize) -> Inov>(v: &mut Vec<Inov>, base: &str, n: usize, cat: u8, f: F) {
    let mut anterior = SEM;
    for k in 1..=n {
        let mut it = Inov::novo(format!("{} {}", base, romano(k)), cat);
        it.id = v.len() as u16;
        it.serie = anterior;
        it.peso = (1.0 - 0.08 * (k as f32 - 1.0)).max(0.35);
        let it = f(it, k);
        anterior = it.id;
        v.push(it);
    }
}

fn unico<F: Fn(Inov) -> Inov>(v: &mut Vec<Inov>, nome: &str, cat: u8, f: F) {
    let mut it = Inov::novo(nome.to_string(), cat);
    it.id = v.len() as u16;
    v.push(f(it));
}

fn construir() -> Vec<Inov> {
    let mut v: Vec<Inov> = Vec::new();
    let polar_acido = SB_POLAR | SB_ACIDO;

    // ---------- 0: membrana e proteção ----------
    serie(&mut v, "Membrana reforçada", 6, 0, |i, _| i.g(G_FRAG, -0.10).g(G_METAB, 0.015));
    serie(&mut v, "Camada S externa", 4, 0, |i, _| i.g(G_FRAG, -0.12).g(G_EFIC, -0.02).sv(polar_acido));
    serie(&mut v, "Cápsula de polissacarídeos", 4, 0, |i, k| {
        let x = i.g(G_FRAG, -0.10).g(G_SOCIAL, 0.03).sv(SB_POLAR);
        if k == 1 {
            x.ex(E_PERIGO, 3.0)
        } else {
            x
        }
    });
    unico(&mut v, "Esteróis na membrana", 0, |i| i.g(G_TEMP, 0.25).g(G_FRAG, -0.05).sv(SB_POLAR | SB_APOLAR));
    unico(&mut v, "Canais iônicos seletivos", 0, |i| i.g(G_EFIC, 0.07));
    unico(&mut v, "Bomba de efluxo de toxinas", 0, |i| i.g(G_FOLEGO, 0.12));
    unico(&mut v, "Poros de importação rápida", 0, |i| i.g(G_ESTOMAGO, 0.12).g(G_AFIN0 + 1, 0.10));
    unico(&mut v, "Lipídios ramificados", 0, |i| i.g(G_TEMP, 0.35).ex(E_QUENTE, 8.0));
    unico(&mut v, "Azotossomo (membrana apolar)", 0, |i| i.g(G_FRAG, -0.15).sv(SB_APOLAR).w(1.5));
    unico(&mut v, "Membrana resistente a ácido", 0, |i| i.g(G_FRAG, -0.20).sv(SB_ACIDO).w(1.5));
    unico(&mut v, "Membrana de silicatos", 0, |i| i.g(G_FRAG, -0.20).sv(SB_FUNDIDO).w(1.5));

    // ---------- 1: metabolismo ----------
    serie(&mut v, "Enzima digestiva", 6, 1, |i, _| i.g(G_EFIC, 0.07));
    serie(&mut v, "Via glicolítica ampliada", 5, 1, |i, _| i.g(G_METAB, 0.07).g(G_ESTOMAGO, 0.04));
    serie(&mut v, "Transportador de açúcar", 5, 1, |i, _| i.g(G_AFIN0 + 1, 0.12));
    serie(&mut v, "Transportador de aminoácidos", 4, 1, |i, _| i.g(G_AFIN0, 0.12));
    serie(&mut v, "Captação de minerais", 4, 1, |i, _| i.g(G_AFIN0 + 2, 0.12));
    serie(&mut v, "Fotossíntese anoxigênica", 6, 1, |i, k| {
        i.g(G_FOTO, 0.13).g(G_AFIN0 + 4, 0.08).ex(E_LUZ, 4.0 + 3.0 * k as f32).rn(RB_CEL | RB_PLANTA)
    });
    serie(&mut v, "Fixação de carbono", 4, 1, |i, _| {
        i.g(G_FOTO, 0.06).g(G_EFIC, 0.05).ge(G_FOTO, 0.2).rn(RB_CEL | RB_PLANTA)
    });
    serie(&mut v, "Quimiossíntese", 4, 1, |i, _| i.g(G_EFIC, 0.07).g(G_AFIN0 + 2, 0.05).ex(E_QUENTE, 5.0));
    serie(&mut v, "Detoxificação de resíduos", 5, 1, |i, _| i.g(G_FOLEGO, 0.12));
    serie(&mut v, "Reserva de glicogênio", 4, 1, |i, _| i.g(G_ESTOMAGO, 0.12));
    serie(&mut v, "Respiração aeróbica", 4, 1, |i, _| i.g(G_EFIC, 0.10).g(G_FOLEGO, 0.05).ge(G_EFIC, 1.0));
    unico(&mut v, "Metabolismo lento", 1, |i| i.g(G_METAB, -0.12).g(G_LONGEV, 0.20).ex(E_ESCASSEZ, 10.0));
    unico(&mut v, "Fermentação eficiente", 1, |i| i.g(G_EFIC, 0.08).g(G_METAB, 0.04));
    unico(&mut v, "Uso de várias fontes de energia", 1, |i| i.g(G_ESTOMAGO, 0.10).g(G_EFIC, 0.06));
    unico(&mut v, "Armazenamento de lipídios", 1, |i| i.g(G_ESTOMAGO, 0.15));
    unico(&mut v, "Quebra de macromoléculas externas", 1, |i| i.g(G_EFIC, 0.08).ex(E_ESCASSEZ, 4.0));

    // ---------- 2: movimento ----------
    serie(&mut v, "Pseudópodes", 6, 2, |i, _| {
        i.g(G_VEL, 0.10).g(G_CURIO, 0.03).rn(RB_CEL | RB_ANIMAL | RB_FUNGO)
    });
    serie(&mut v, "Citoesqueleto contrátil", 4, 2, |i, _| i.g(G_VEL, 0.07).g(G_TAM, 0.03));
    unico(&mut v, "Flagelo rudimentar", 2, |i| i.k(K_FLAGELO).g(G_VEL, 0.30).w(0.9));
    unico(&mut v, "Cílios curtos", 2, |i| i.k(K_CILIOS).g(G_VEL, 0.15).g(G_CURIO, 0.10).w(0.9));
    serie(&mut v, "Motor flagelar", 4, 2, |i, _| i.rq(K_FLAGELO).g(G_VEL, 0.12));
    serie(&mut v, "Batimento ciliar coordenado", 4, 2, |i, _| i.rq(K_CILIOS).g(G_VEL, 0.08).g(G_EFIC, 0.03));
    unico(&mut v, "Deslizamento sobre superfícies", 2, |i| i.g(G_VEL, 0.10));
    unico(&mut v, "Natação em espiral", 2, |i| i.rq(K_FLAGELO).g(G_VEL, 0.10).g(G_INTEL, 0.04));
    unico(&mut v, "Âncoras contra a correnteza", 2, |i| i.g(G_FRAG, -0.05).ex(E_CORRENTE, 10.0));
    unico(&mut v, "Aproveitamento de correntes", 2, |i| i.g(G_EFIC, 0.05).ex(E_CORRENTE, 8.0));

    // ---------- 3: sensores ----------
    unico(&mut v, "Mancha fotossensível", 3, |i| i.k(K_LUZREC).g(G_VISAO, 0.15).ex(E_LUZ, 5.0));
    serie(&mut v, "Fotorreceptor", 5, 3, |i, _| i.rq(K_LUZREC).g(G_VISAO, 0.10).g(G_INTEL, 0.03));
    serie(&mut v, "Quimiorreceptor", 5, 3, |i, _| i.g(G_INTEL, 0.04).g(G_CURIO, 0.06));
    serie(&mut v, "Sensor de toque", 3, 3, |i, _| i.g(G_CURIO, 0.08).g(G_MEDO, 0.03));
    serie(&mut v, "Termossensor", 3, 3, |i, _| i.g(G_TEMP, 0.12).g(G_INTEL, 0.02));
    serie(&mut v, "Memória química", 4, 3, |i, _| i.g(G_INTEL, 0.10).ge(G_INTEL, 0.7));
    serie(&mut v, "Sensor de gradiente", 4, 3, |i, _| i.g(G_VISAO, 0.06).g(G_CURIO, 0.04));
    unico(&mut v, "Sensor de correnteza", 3, |i| i.g(G_VISAO, 0.05).ex(E_CORRENTE, 6.0));
    unico(&mut v, "Percepção de perigo", 3, |i| i.g(G_MEDO, 0.20).g(G_VISAO, 0.08).ex(E_PERIGO, 3.0));

    // ---------- 4: tolerâncias ----------
    serie(&mut v, "Proteínas de choque térmico", 6, 4, |i, k| i.g(G_TEMP, 0.20).ex(E_QUENTE, 4.0 + 2.0 * k as f32));
    serie(&mut v, "Proteínas anticongelantes", 5, 4, |i, k| i.g(G_TEMP, 0.20).ex(E_FRIO, 4.0 + 2.0 * k as f32));
    serie(&mut v, "Reparo de DNA", 6, 4, |i, _| i.g(G_REGEN, 0.12).g(G_LONGEV, 0.04));
    serie(&mut v, "Antioxidantes", 4, 4, |i, _| i.g(G_LONGEV, 0.08).g(G_FOLEGO, 0.05));
    serie(&mut v, "Tolerância osmótica", 4, 4, |i, _| i.g(G_FOLEGO, 0.08).g(G_TEMP, 0.05));
    unico(&mut v, "Resistência à radiação ultravioleta", 4, |i| i.g(G_LONGEV, 0.10).g(G_REGEN, 0.10).ex(E_LUZ, 20.0));
    unico(&mut v, "Esporulação", 4, |i| i.g(G_LONGEV, 0.35).g(G_METAB, -0.10).ex(E_ESCASSEZ, 25.0));
    unico(&mut v, "Cisto de resistência", 4, |i| i.g(G_LONGEV, 0.25).g(G_FRAG, -0.10).ex(E_ESCASSEZ, 15.0));
    unico(&mut v, "Tolerância à escuridão", 4, |i| i.g(G_EFIC, 0.05).g(G_LONGEV, 0.05).ex(E_ESCURO, 10.0));

    // ---------- 5: predação e defesa ----------
    serie(&mut v, "Fagocitose", 6, 5, |i, k| {
        i.g(G_AGRES, 0.10).g(G_ESTOMAGO, 0.03).ex(E_ESCASSEZ, 4.0 + 4.0 * k as f32).rn(RB_CEL | RB_ANIMAL | RB_FUNGO)
    });
    serie(&mut v, "Enzimas líticas", 4, 5, |i, _| {
        i.g(G_AGRES, 0.05).g(G_EFIC, 0.03).rn(RB_CEL | RB_ANIMAL | RB_FUNGO)
    });
    serie(&mut v, "Toxina de defesa", 5, 5, |i, k| i.g(G_FRAG, -0.04).g(G_MEDO, -0.03).ex(E_PERIGO, 2.0 + 2.0 * k as f32));
    serie(&mut v, "Reconhecimento de parentesco", 3, 5, |i, _| i.g(G_SOCIAL, 0.12));
    unico(&mut v, "Alarme químico", 5, |i| i.g(G_MEDO, 0.25).g(G_SOCIAL, 0.05).ex(E_PERIGO, 5.0));
    unico(&mut v, "Fuga rápida", 5, |i| i.g(G_VEL, 0.15).g(G_MEDO, 0.10).ex(E_PERIGO, 6.0));
    unico(&mut v, "Camuflagem química", 5, |i| i.g(G_FRAG, -0.06).ex(E_PERIGO, 8.0));

    // ---------- 6: reprodução e vida ----------
    serie(&mut v, "Divisão acelerada", 6, 6, |i, _| i.g(G_FERT, 0.10));
    serie(&mut v, "Replicação de alta fidelidade", 4, 6, |i, _| i.g(G_REGEN, 0.06).g(G_LONGEV, 0.05));
    serie(&mut v, "Longevidade celular", 5, 6, |i, _| i.g(G_LONGEV, 0.12));
    serie(&mut v, "Aumento de tamanho", 5, 6, |i, _| i.g(G_TAM, 0.10).g(G_ESTOMAGO, 0.03));
    serie(&mut v, "Vida mais robusta", 4, 6, |i, _| i.g(G_VIDA, 0.12));
    unico(&mut v, "Divisão assimétrica", 6, |i| i.g(G_FERT, 0.10).g(G_VIDA, 0.10));
    unico(&mut v, "Regeneração rápida", 6, |i| i.g(G_REGEN, 0.20));
    unico(&mut v, "Crescimento acelerado", 6, |i| i.g(G_METAB, 0.05).g(G_TAM, 0.08));

    // ---------- 7: social e adesão ----------
    unico(&mut v, "Moléculas de adesão", 7, |i| i.k(K_ADESAO).g(G_SOCIAL, 0.40).ex(E_APERTO, 4.0).w(2.0));
    unico(&mut v, "Caderinas primitivas", 7, |i| i.k(K_ADESAO).g(G_SOCIAL, 0.35).ex(E_APERTO, 6.0).w(0.8));
    unico(&mut v, "Lectinas de superfície", 7, |i| i.k(K_ADESAO).g(G_SOCIAL, 0.30).ex(E_APERTO, 6.0).w(0.8));
    unico(&mut v, "Integrinas primitivas", 7, |i| i.k(K_ADESAO).g(G_SOCIAL, 0.30).ex(E_APERTO, 8.0).w(0.6));
    serie(&mut v, "Quorum sensing", 5, 7, |i, _| i.g(G_SOCIAL, 0.10).g(G_INTEL, 0.03));
    serie(&mut v, "Biofilme", 4, 7, |i, _| i.g(G_SOCIAL, 0.08).g(G_FRAG, -0.05).sv(polar_acido | SB_APOLAR));
    unico(&mut v, "Matriz de muco", 7, |i| i.g(G_SOCIAL, 0.10).g(G_FRAG, -0.05));
    unico(&mut v, "Junções comunicantes", 7, |i| i.rq(K_ADESAO).g(G_SOCIAL, 0.15).g(G_INTEL, 0.05).rn(RB_ANIMAL | RB_CEL));
    unico(&mut v, "Sinalização entre células", 7, |i| i.rq(K_ADESAO).g(G_INTEL, 0.08));
    unico(&mut v, "Cooperação metabólica", 7, |i| i.g(G_SOCIAL, 0.10).g(G_EFIC, 0.04));

    // ---------- 8: estruturas celulares (componentes) ----------
    unico(&mut v, "Envelope nuclear primitivo", 8, |i| i.k(K_NUCLEO).g(G_INTEL, 0.15).ge(G_INTEL, 0.6).w(0.6));
    unico(&mut v, "Núcleo com poros", 8, |i| i.k(K_NUCLEO).g(G_INTEL, 0.12).ge(G_INTEL, 0.6).w(0.5));
    unico(&mut v, "Cromossomos organizados", 8, |i| i.k(K_NUCLEO).g(G_REGEN, 0.10).ge(G_INTEL, 0.6).w(0.4));
    unico(&mut v, "Parede de peptideoglicano", 8, |i| i.k(K_PAREDE).g(G_FRAG, -0.20).sv(polar_acido).w(0.6));
    unico(&mut v, "Parede de celulose", 8, |i| i.k(K_PAREDE).g(G_FRAG, -0.18).sv(SB_POLAR).rn(RB_CEL | RB_PLANTA).w(0.6));
    unico(&mut v, "Parede de quitina", 8, |i| i.k(K_PAREDE).g(G_FRAG, -0.18).sv(SB_POLAR).rn(RB_CEL | RB_FUNGO).w(0.6));
    unico(&mut v, "Parede de sílica", 8, |i| i.k(K_PAREDE).g(G_FRAG, -0.20).sv(SB_POLAR | SB_FUNDIDO).w(0.4));
    unico(&mut v, "Parede mineral", 8, |i| i.k(K_PAREDE).g(G_FRAG, -0.22).sv(SB_ACIDO | SB_FUNDIDO).w(0.8));
    unico(&mut v, "Parede de polímeros apolares", 8, |i| i.k(K_PAREDE).g(G_FRAG, -0.18).sv(SB_APOLAR).w(0.8));
    unico(&mut v, "Colágeno primitivo", 8, |i| i.k(K_MATRIZ).g(G_SOCIAL, 0.10).rn(RB_ANIMAL | RB_CEL).w(0.6));
    unico(&mut v, "Matriz de proteoglicanos", 8, |i| i.k(K_MATRIZ).g(G_SOCIAL, 0.05).w(0.5));
    unico(&mut v, "Glicocálice espesso", 8, |i| i.k(K_MATRIZ).g(G_FRAG, -0.08).w(0.6));
    unico(&mut v, "Tilacoides organizados", 8, |i| {
        i.k(K_CLORO).g(G_FOTO, 0.20).ge(G_FOTO, 0.25).ex(E_LUZ, 8.0).rn(RB_CEL | RB_PLANTA).w(0.5)
    });
    unico(&mut v, "Cloroplasto de membrana dupla", 8, |i| {
        i.k(K_CLORO).g(G_FOTO, 0.25).ge(G_FOTO, 0.4).rn(RB_CEL | RB_PLANTA).w(0.3)
    });
    unico(&mut v, "Membrana respiratória interna", 8, |i| i.k(K_MITO).g(G_EFIC, 0.15).ge(G_EFIC, 0.95).w(0.5));
    unico(&mut v, "Cristas respiratórias", 8, |i| i.k(K_MITO).g(G_EFIC, 0.12).ge(G_EFIC, 1.0).w(0.3));
    unico(&mut v, "Vesículas de secreção", 8, |i| i.k(K_VESIC).g(G_ESTOMAGO, 0.05).w(0.7));
    unico(&mut v, "Aparato de Golgi primitivo", 8, |i| i.k(K_VESIC).g(G_ESTOMAGO, 0.08).w(0.4));
    unico(&mut v, "Vacúolo de armazenamento", 8, |i| i.k(K_AGUA).g(G_ESTOMAGO, 0.10).w(0.7));
    unico(&mut v, "Vacúolo contrátil", 8, |i| i.k(K_AGUA).g(G_FOLEGO, 0.10).w(0.5));

    v
}

static LISTA: OnceLock<Vec<Inov>> = OnceLock::new();

pub fn lista() -> &'static [Inov] {
    LISTA.get_or_init(construir).as_slice()
}

pub fn por_id(id: u16) -> Option<&'static Inov> {
    lista().get(id as usize)
}

pub fn nome(id: u16) -> &'static str {
    match por_id(id) {
        Some(i) => i.nome.as_str(),
        None => "?",
    }
}

/// O que a célula/linhagem é agora (para saber o que pode ganhar).
pub struct CtxCel<'a> {
    pub genes: &'a [f32; NG],
    pub comp: u16,
    pub exp: &'a [f32; N_EXP],
    pub tem: &'a [u16],
    /// máscara RB_* do estado atual (célula solitária = RB_CEL)
    pub reino: u8,
    /// classe do solvente do planeta (SV_*)
    pub solv: u8,
    /// afinidade da linhagem por cada classe de solvente (a do planeta nasce em 1.0)
    pub afin: &'a [f32; 4],
}

pub fn elegivel(i: &Inov, c: &CtxCel) -> bool {
    if (i.reino & c.reino) == 0 {
        return false;
    }
    if i.comp != 0 && (c.comp & i.comp) != 0 {
        return false;
    }
    if (i.req_comp & c.comp) != i.req_comp || (i.proibe_comp & c.comp) != 0 {
        return false;
    }
    if c.tem.contains(&i.id) {
        return false;
    }
    if i.serie != SEM && !c.tem.contains(&i.serie) {
        return false;
    }
    if i.exp != 255 && c.exp[i.exp as usize] < i.exp_min {
        return false;
    }
    if i.gen != 255 && c.genes[i.gen as usize] < i.gen_min {
        return false;
    }
    // faz sentido no solvente do planeta, ou a linhagem já "sentiu" uma classe em que faz sentido
    if (i.solv & (1u8 << c.solv.min(3))) != 0 {
        return true;
    }
    for k in 0..4usize {
        if (i.solv & (1u8 << k)) != 0 && c.afin[k] >= 0.3 {
            return true;
        }
    }
    false
}

/// sorteia uma inovação elegível, ponderada pelo peso
pub fn sortear(rng: &mut Rng, c: &CtxCel) -> Option<u16> {
    let l = lista();
    let mut tot = 0.0f32;
    for i in l.iter() {
        if elegivel(i, c) {
            tot += i.peso;
        }
    }
    if tot <= 0.0 {
        return None;
    }
    let mut x = rng.f() * tot;
    for i in l.iter() {
        if elegivel(i, c) {
            if x < i.peso {
                return Some(i.id);
            }
            x -= i.peso;
        }
    }
    None
}

/// aplica os efeitos nos genes e no conjunto de componentes
pub fn aplicar(i: &Inov, genes: &mut [f32; NG], comp: &mut u16) {
    if i.g1 != 255 {
        genes[i.g1 as usize] += i.d1;
    }
    if i.g2 != 255 {
        genes[i.g2 as usize] += i.d2;
    }
    *comp |= i.comp;
    for g in genes.iter_mut() {
        if *g < 0.0 {
            *g = 0.0;
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn l_by_name(n: &str) -> &'static Inov {
        lista().iter().find(|i| i.nome == n).unwrap_or_else(|| panic!("sem inovacao {}", n))
    }

    #[test]
    fn lista_grande_e_coerente() {
        let l = lista();
        assert!(l.len() >= 220, "so {} inovacoes", l.len());
        assert!(l.len() < 0xFFFF);
        let mut nomes: Vec<&str> = l.iter().map(|i| i.nome.as_str()).collect();
        nomes.sort();
        nomes.dedup();
        assert_eq!(nomes.len(), l.len(), "nomes repetidos");
        for (k, i) in l.iter().enumerate() {
            assert_eq!(i.id as usize, k);
            if i.serie != SEM {
                assert!(i.serie < i.id, "serie fora de ordem em {}", i.nome);
            }
            assert!(i.cat < 9);
            assert!(i.solv != 0 && i.reino != 0);
        }
    }

    #[test]
    fn todo_componente_tem_origem() {
        let l = lista();
        for k in 0..N_COMP {
            let mask = 1u16 << k;
            let n = l.iter().filter(|i| i.comp == mask).count();
            assert!(n >= 1, "componente {} sem inovacao", NOMES_COMP[k]);
        }
        let adesao = l.iter().filter(|i| i.comp == K_ADESAO).count();
        assert!(adesao >= 3);
    }

    #[test]
    fn requisitos_fazem_sentido() {
        let genes = [1.0f32; NG];
        let exp_zero = [0.0f32; N_EXP];
        let mut exp1 = [0.0f32; N_EXP];
        exp1[E_APERTO] = 10.0;
        exp1[E_ESCASSEZ] = 99.0;
        let afin = [1.0f32, 0.0, 0.0, 0.0];
        let mut c = CtxCel { genes: &genes, comp: 0, exp: &exp_zero, tem: &[], reino: RB_CEL, solv: SV_POLAR, afin: &afin };
        let adesao = l_by_name("Moléculas de adesão");
        // sem ter sentido aperto, não há adesão
        assert!(!elegivel(adesao, &c));
        c.exp = &exp1;
        assert!(elegivel(adesao, &c));
        // série: o nível II só depois do I
        let m1 = l_by_name("Membrana reforçada I");
        let m2 = l_by_name("Membrana reforçada II");
        assert!(!elegivel(m2, &c));
        let tem = [m1.id];
        c.tem = &tem;
        assert!(elegivel(m2, &c));
        assert!(!elegivel(m1, &c));
        // planta não ganha fagocitose (mutação de célula animal)
        let fag = l_by_name("Fagocitose I");
        c.tem = &[];
        c.reino = RB_PLANTA;
        assert!(!elegivel(fag, &c));
        c.reino = RB_CEL;
        assert!(elegivel(fag, &c));
    }

    #[test]
    fn solvente_importa() {
        let genes = [1.0f32; NG];
        let exp = [50.0f32; N_EXP];
        let afin_acido = [0.0f32, 1.0, 0.0, 0.0];
        let afin_misto = [0.5f32, 1.0, 0.0, 0.0];
        let c = CtxCel { genes: &genes, comp: 0, exp: &exp, tem: &[], reino: RB_CEL, solv: SV_ACIDO, afin: &afin_acido };
        // parede de celulose só existe para quem tem química de água
        assert!(!elegivel(l_by_name("Parede de celulose"), &c));
        assert!(elegivel(l_by_name("Parede mineral"), &c));
        // depois de sentir água (afinidade polar), passa a poder
        let c2 = CtxCel { genes: &genes, comp: 0, exp: &exp, tem: &[], reino: RB_CEL, solv: SV_ACIDO, afin: &afin_misto };
        assert!(elegivel(l_by_name("Parede de celulose"), &c2));
    }

    #[test]
    fn sorteio_e_aplicacao() {
        let mut rng = Rng::novo(3);
        let mut genes = [1.0f32; NG];
        let exp = [30.0f32; N_EXP];
        let afin = [1.0f32, 0.0, 0.0, 0.0];
        let mut comp = 0u16;
        let mut tem: Vec<u16> = Vec::new();
        for _ in 0..200 {
            let escolha = {
                let c = CtxCel { genes: &genes, comp, exp: &exp, tem: &tem, reino: RB_CEL, solv: SV_POLAR, afin: &afin };
                sortear(&mut rng, &c)
            };
            if let Some(id) = escolha {
                let i = por_id(id).unwrap();
                aplicar(i, &mut genes, &mut comp);
                tem.push(id);
            }
        }
        assert!(tem.len() > 50);
        assert!(genes.iter().all(|g| g.is_finite() && *g >= 0.0));
        let mut s = tem.clone();
        s.sort();
        s.dedup();
        assert_eq!(s.len(), tem.len(), "ganhou a mesma inovacao duas vezes");
    }
}
