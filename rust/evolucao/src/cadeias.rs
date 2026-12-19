//! Cadeias de adaptação dos seres grandes (animais, plantas e fungos).
//! Cada cadeia é uma lista longa de etapas (olhos têm 23). Ter a etapa N deixa a etapa N+1
//! um pouco mais provável (momento), e cada tentativa que falha ainda deixa o corpo "se
//! preparando" (preparação). O que empurra uma cadeia é a NECESSIDADE: quem precisa de olhos
//! (luz, predadores, fome) vai tendendo a ter olhos, cada vez mais perto, até conseguir.

use crate::stat;

/// tamanho dos arrays de etapas por ser (precisa ser >= número de cadeias)
pub const NCAD: usize = 48;

// ---------- funções de necessidade ----------
pub const N_VISAO: u8 = 1;
pub const N_NADAR: u8 = 2;
pub const N_ANDAR: u8 = 3;
pub const N_AR: u8 = 4;
pub const N_DEFESA: u8 = 5;
pub const N_CACA: u8 = 6;
pub const N_FRIO: u8 = 7;
pub const N_TAMANHO: u8 = 9;
pub const N_SOCIAL: u8 = 10;
pub const N_NERVO: u8 = 11;
pub const N_ESCURO: u8 = 12;
pub const N_ALTURA: u8 = 13;
pub const N_SECO: u8 = 14;
pub const N_REPRO: u8 = 15;
pub const N_VOO: u8 = 16;
pub const N_ESCAVAR: u8 = 17;
pub const N_FORMA: u8 = 18;
pub const N_IMUNE: u8 = 19;
pub const N_METAB: u8 = 20;
pub const N_SOLO: u8 = 21;
pub const N_TERMO: u8 = 22;
pub const N_AUDIO: u8 = 23;
pub const N_OSMO: u8 = 24;
pub const N_FOLHA: u8 = 25;

/// situação do ser naquele momento (tudo entre 0 e 1)
#[derive(Clone, Copy, Default, Debug)]
pub struct Ctx {
    pub agua: f32,
    pub raso: f32,
    pub terra: f32,
    pub luz: f32,
    pub predacao: f32,
    pub escassez: f32,
    pub frio: f32,
    pub calor: f32,
    pub aperto: f32,
}

pub fn necessidade(n: u8, c: &Ctx) -> f32 {
    let v = match n {
        N_VISAO => c.luz * (0.25 + 0.55 * c.predacao + 0.45 * c.escassez) + 0.05,
        N_NADAR => c.agua.max(c.raso * 0.5) * (0.25 + 0.5 * c.escassez + 0.5 * c.predacao),
        N_ANDAR => c.terra * (0.5 + 0.4 * c.escassez + 0.3 * c.predacao) + c.raso * 0.4,
        N_AR => c.raso * 0.55 + c.terra * 0.9 + c.agua * c.aperto * 0.2,
        N_DEFESA => c.predacao * 1.1,
        N_CACA => c.escassez * 0.9 + 0.1,
        N_FRIO => c.frio * 1.1 + c.terra * 0.2,
        N_TAMANHO => 0.25 * c.predacao + 0.35 * c.escassez + 0.2 * c.aperto,
        N_SOCIAL => 0.5 * c.predacao + 0.3 * c.aperto + 0.15,
        N_NERVO => 0.3 * c.escassez + 0.3 * c.predacao + 0.2,
        N_ESCURO => (1.0 - c.luz) * c.agua + 0.05,
        N_ALTURA => c.aperto * 0.9 + 0.15,
        N_SECO => c.terra + c.raso * 0.3,
        N_REPRO => 0.15 + 0.4 * c.predacao + 0.1 * c.escassez,
        N_VOO => c.terra * (0.2 + 0.5 * c.predacao + 0.4 * c.escassez),
        N_ESCAVAR => c.terra * (0.2 + 0.5 * c.predacao + 0.3 * (c.frio + c.calor)),
        N_FORMA => 0.25,
        N_IMUNE => c.aperto * 0.5 + 0.2,
        N_METAB => 0.2 + 0.5 * c.escassez,
        N_SOLO => c.terra * 0.6 + 0.2,
        N_TERMO => (c.frio + c.calor) * 0.9,
        N_AUDIO => 0.1 + 0.4 * c.predacao + 0.4 * (1.0 - c.luz),
        N_OSMO => c.raso * 0.6 + c.agua * 0.15,
        N_FOLHA => c.aperto * 0.5 + c.luz * 0.25 + 0.1,
        _ => 0.12,
    };
    v.clamp(0.0, 1.5)
}

pub struct Cadeia {
    pub nome: &'static str,
    /// quais reinos podem ter: bit 0 animal, bit 1 planta, bit 2 fungo
    pub reinos: u8,
    pub nec: u8,
    /// efeito total ao completar a cadeia: (status, quanto), dividido igualmente pelas etapas
    pub ef: [(u8, f32); 2],
    /// pré-requisitos: (outra cadeia, etapa mínima dela, vale para etapas a partir de)
    pub req: &'static [(u8, u8, u8)],
    pub etapas: &'static [&'static str],
}

// ids das cadeias (a posição em CADEIAS; um teste confere os nomes)
pub const C_OLHOS: usize = 0;
pub const C_NATACAO: usize = 1;
pub const C_MEMBROS: usize = 2;
pub const C_ESQUELETO: usize = 3;
pub const C_BOCA: usize = 4;
pub const C_DIGESTAO: usize = 5;
pub const C_NERVOSO: usize = 6;
pub const C_RESP: usize = 7;
pub const C_CIRC: usize = 8;
pub const C_COBERTURA: usize = 9;
pub const C_DEFESA: usize = 10;
pub const C_AUDICAO: usize = 11;
pub const C_OLFATO: usize = 12;
pub const C_TATO: usize = 13;
pub const C_TERMO: usize = 14;
pub const C_REPRO: usize = 15;
pub const C_TAMANHO: usize = 16;
pub const C_FORMA: usize = 17;
pub const C_VOO: usize = 18;
pub const C_ESCAVAR: usize = 19;
pub const C_ELETRO: usize = 20;
pub const C_BIOLUZ: usize = 21;
pub const C_SOCIAL: usize = 22;
pub const C_DORMENCIA: usize = 23;
pub const C_OSMO: usize = 24;
pub const C_IMUNE: usize = 25;
pub const C_METAB: usize = 26;
pub const C_CAULE: usize = 27;
pub const C_RAIZES: usize = 28;
pub const C_FOLHAS: usize = 29;
pub const C_VASOS: usize = 30;
pub const C_MADEIRA: usize = 31;
pub const C_CUTICULA: usize = 32;
pub const C_COPA: usize = 33;
pub const C_FLORES: usize = 34;
pub const C_SEMENTES: usize = 35;
pub const C_DEFVEG: usize = 36;
pub const C_MICORRIZA: usize = 37;
pub const C_TOLVEG: usize = 38;
pub const C_HIFAS: usize = 39;
pub const C_MICELIO: usize = 40;
pub const C_ENZIMAS: usize = 41;
pub const C_FRUTIF: usize = 42;
pub const C_ESPOROS: usize = 43;
pub const C_SIMBIOSE: usize = 44;
pub const C_FUNGDEF: usize = 45;

const A: u8 = 1; // animal
const P: u8 = 2; // planta
const F: u8 = 4; // fungo

pub static CADEIAS: &[Cadeia] = &[
    // ---------------- animais ----------------
    Cadeia {
        nome: "Olhos",
        reinos: A,
        nec: N_VISAO,
        ef: [(stat::VISAO, 0.8), (stat::COMPLEX, 0.1)],
        req: &[],
        etapas: &[
            "mancha fotossensível",
            "mancha com receptores agrupados",
            "sensor da direção da luz",
            "mancha pigmentada com sombra",
            "depressão rasa (olho em fosseta)",
            "taça pigmentada",
            "taça funda",
            "abertura estreita (olho de orifício)",
            "câmara escura com humor aquoso",
            "câmara com gel vítreo",
            "membrana transparente protetora",
            "lente rudimentar",
            "lente de foco fixo",
            "lente de foco ajustável",
            "músculos de acomodação",
            "íris primitiva",
            "pupila adaptável",
            "retina com bastonetes",
            "retina com cones",
            "visão de cores",
            "fóvea de alta nitidez",
            "pálpebras e glândulas lacrimais",
            "olhos frontais (visão estereoscópica)",
        ],
    },
    Cadeia {
        nome: "Natação",
        reinos: A,
        nec: N_NADAR,
        ef: [(stat::VEL, 0.35), (stat::FOLEGO, 0.1)],
        req: &[(C_FORMA as u8, 3, 6)],
        etapas: &[
            "cílios locomotores",
            "flagelo coordenado",
            "ondulação do corpo",
            "contrações musculares simples",
            "natação por jato",
            "nadadeira caudal primitiva",
            "prega dorsal de nado",
            "nadadeiras laterais",
            "cauda propulsora",
            "nadadeira dorsal estabilizadora",
            "nadadeiras pares",
            "corpo hidrodinâmico",
            "bexiga natatória de controle",
            "nado de alta velocidade",
        ],
    },
    Cadeia {
        nome: "Membros",
        reinos: A,
        nec: N_ANDAR,
        ef: [(stat::VEL, 0.35), (stat::OSSOS, -0.1)],
        req: &[(C_ESQUELETO as u8, 4, 5), (C_ESQUELETO as u8, 9, 9), (C_NATACAO as u8, 6, 4)],
        etapas: &[
            "pseudópodes de apoio",
            "lobos corporais",
            "protuberâncias musculares",
            "nadadeiras lobadas",
            "membros curtos articulados",
            "ossos longos nos membros",
            "patas rudimentares",
            "pernas que sustentam o corpo",
            "pés com dedos",
            "dedos articulados",
            "garras",
            "pernas longas de corrida",
            "pernas posteriores fortes",
            "mãos com polegar oposto",
            "membros especializados",
            "locomoção em alta velocidade",
        ],
    },
    Cadeia {
        nome: "Esqueleto",
        reinos: A,
        nec: N_TAMANHO,
        ef: [(stat::OSSOS, -0.5), (stat::TAM, 0.15)],
        req: &[],
        etapas: &[
            "matriz de suporte",
            "hidroesqueleto",
            "cutícula flexível",
            "placas de proteção",
            "exoesqueleto fino",
            "exoesqueleto articulado",
            "notocorda",
            "cartilagem",
            "coluna cartilaginosa",
            "vértebras primitivas",
            "ossos finos",
            "coluna óssea",
            "costelas",
            "crânio ósseo",
            "ossos densos",
            "esqueleto completo",
        ],
    },
    Cadeia {
        nome: "Boca",
        reinos: A,
        nec: N_CACA,
        ef: [(stat::AGRESS, 0.25), (stat::ESTOMAGO, 0.1)],
        req: &[(C_DIGESTAO as u8, 2, 3)],
        etapas: &[
            "poro de ingestão",
            "abertura simples",
            "boca com cílios",
            "boca com lábios",
            "mandíbulas primitivas",
            "dentes rudimentares",
            "dentes afiados",
            "dentes especializados",
            "bico córneo",
            "língua muscular",
            "boca com glândulas de saliva",
            "garras bucais",
            "mandíbula poderosa",
            "mordida em tesoura",
            "boca especializada na dieta",
        ],
    },
    Cadeia {
        nome: "Digestão",
        reinos: A,
        nec: N_CACA,
        ef: [(stat::ESTOMAGO, 0.35), (stat::VIDA, 0.05)],
        req: &[],
        etapas: &[
            "vacúolos digestivos",
            "cavidade digestiva",
            "saco digestivo simples",
            "tubo digestivo",
            "boca e ânus separados",
            "estômago",
            "enzimas gástricas",
            "intestino delgado",
            "glândulas digestivas",
            "fígado primitivo",
            "flora intestinal simbionte",
            "digestão especializada",
        ],
    },
    Cadeia {
        nome: "Sistema nervoso",
        reinos: A,
        nec: N_NERVO,
        ef: [(stat::INTEL, 0.7), (stat::COMPLEX, 0.2)],
        req: &[(C_FORMA as u8, 6, 7)],
        etapas: &[
            "sinalização química",
            "rede de nervos difusa",
            "células sensoriais",
            "anéis nervosos",
            "gânglios",
            "cordão nervoso",
            "gânglio cefálico",
            "cérebro primitivo",
            "lobos sensoriais",
            "cerebelo",
            "memória de curto prazo",
            "memória de longo prazo",
            "córtex primitivo",
            "aprendizado",
            "córtex dobrado",
            "planejamento",
            "reconhecimento de indivíduos",
            "cooperação complexa",
            "comunicação simbólica",
            "cérebro avançado",
        ],
    },
    Cadeia {
        nome: "Respiração",
        reinos: A,
        nec: N_AR,
        ef: [(stat::FOLEGO, 0.5), (stat::VIDA, 0.05)],
        req: &[(C_CIRC as u8, 4, 9)],
        etapas: &[
            "difusão pela superfície",
            "trocas pela pele úmida",
            "brânquias externas",
            "brânquias internas",
            "bombeamento de água",
            "bexiga de gás",
            "espiráculos",
            "traqueias",
            "pulmões rudimentares",
            "sacos de ar",
            "pulmões alveolares",
            "diafragma",
            "respiração dupla (água e ar)",
            "pulmões de alto rendimento",
        ],
    },
    Cadeia {
        nome: "Circulação",
        reinos: A,
        nec: N_METAB,
        ef: [(stat::VIDA, 0.3), (stat::FOLEGO, 0.2)],
        req: &[(C_RESP as u8, 2, 4)],
        etapas: &[
            "difusão entre células",
            "fluido interno",
            "vasos simples",
            "coração tubular",
            "coração de duas câmaras",
            "circulação fechada",
            "coração de três câmaras",
            "pigmento respiratório",
            "coração de quatro câmaras",
            "capilares densos",
            "sangue de alta capacidade",
            "circulação dupla",
        ],
    },
    Cadeia {
        nome: "Cobertura do corpo",
        reinos: A,
        nec: N_FRIO,
        ef: [(stat::RFRIO, 0.25), (stat::OSSOS, -0.1)],
        req: &[],
        etapas: &[
            "muco protetor",
            "película lisa",
            "pele fina",
            "escamas pequenas",
            "escamas rígidas",
            "pele grossa",
            "carapaça leve",
            "pelos curtos",
            "pelagem densa",
            "penugem",
            "penas simples",
            "penas de voo",
            "gordura isolante",
            "cobertura especializada",
        ],
    },
    Cadeia {
        nome: "Defesas",
        reinos: A,
        nec: N_DEFESA,
        ef: [(stat::VIDA, 0.2), (stat::OSSOS, -0.15)],
        req: &[],
        etapas: &[
            "toxinas fracas",
            "espinhos curtos",
            "muco repelente",
            "placas defensivas",
            "concha simples",
            "concha espiralada",
            "toxinas fortes",
            "espinhos longos",
            "camuflagem de cor",
            "camuflagem de forma",
            "mimetismo",
            "jatos defensivos",
            "armadura completa",
            "defesa combinada",
        ],
    },
    Cadeia {
        nome: "Audição",
        reinos: A,
        nec: N_AUDIO,
        ef: [(stat::VISAO, 0.15), (stat::INTEL, 0.1)],
        req: &[(C_NERVOSO as u8, 3, 3), (C_ESQUELETO as u8, 10, 7)],
        etapas: &[
            "sensor de vibração",
            "pelos sensoriais",
            "linha lateral",
            "otólitos de equilíbrio",
            "ouvido interno simples",
            "membrana timpânica",
            "ossículos",
            "cóclea",
            "audição ampla",
            "audição direcional",
            "audição ultrassônica",
            "ecolocalização",
        ],
    },
    Cadeia {
        nome: "Olfato",
        reinos: A,
        nec: N_CACA,
        ef: [(stat::VISAO, 0.15), (stat::ESTOMAGO, 0.05)],
        req: &[(C_NERVOSO as u8, 3, 3), (C_FORMA as u8, 5, 4)],
        etapas: &[
            "sensor químico",
            "quimiorrecepção na superfície",
            "fossetas olfativas",
            "narinas",
            "epitélio olfativo",
            "bulbo olfativo",
            "olfato apurado",
            "órgão vomeronasal",
            "faro de longa distância",
            "olfato de precisão",
        ],
    },
    Cadeia {
        nome: "Tato e antenas",
        reinos: A,
        nec: N_NERVO,
        ef: [(stat::VISAO, 0.1), (stat::INTEL, 0.05)],
        req: &[(C_NERVOSO as u8, 2, 2)],
        etapas: &[
            "pelos táteis",
            "tentáculos sensoriais",
            "antenas curtas",
            "antenas longas",
            "bigodes",
            "receptores de pressão",
            "receptores de temperatura",
            "pele sensível",
            "órgãos de dor",
            "tato refinado",
        ],
    },
    Cadeia {
        nome: "Temperatura do corpo",
        reinos: A,
        nec: N_TERMO,
        ef: [(stat::RFRIO, 0.35), (stat::RCALOR, 0.25)],
        req: &[],
        etapas: &[
            "tolerância a variações",
            "pigmentos de calor",
            "comportamento de aquecimento",
            "camada de gordura",
            "isolamento corporal",
            "tremor muscular",
            "controle do fluxo de sangue",
            "metabolismo aquecedor",
            "sangue quente parcial",
            "temperatura estável",
        ],
    },
    Cadeia {
        nome: "Reprodução",
        reinos: A,
        nec: N_REPRO,
        ef: [(stat::FERT, 0.4), (stat::LONG, 0.05)],
        req: &[],
        etapas: &[
            "divisão por brotamento",
            "fragmentação",
            "liberação de gametas",
            "fecundação externa",
            "fecundação interna",
            "ovos com casca mole",
            "ovos com casca dura",
            "ninhos",
            "cuidado com os ovos",
            "gestação curta",
            "cuidado dos filhotes",
            "cuidado parental prolongado",
        ],
    },
    Cadeia {
        nome: "Tamanho do corpo",
        reinos: A,
        nec: N_TAMANHO,
        ef: [(stat::TAM, 0.6), (stat::VIDA, 0.1)],
        req: &[],
        etapas: &[
            "crescimento lento",
            "corpo um pouco maior",
            "corpo robusto",
            "tamanho médio",
            "crescimento contínuo",
            "grande porte",
            "porte avantajado",
            "corpo muito grande",
            "gigantismo parcial",
            "porte enorme",
            "tamanho colossal",
            "gigante",
        ],
    },
    Cadeia {
        nome: "Forma do corpo",
        reinos: A,
        nec: N_FORMA,
        ef: [(stat::COMPLEX, 0.3), (stat::VEL, 0.05)],
        req: &[],
        etapas: &[
            "esfera",
            "esfera alongada",
            "ovoide",
            "simetria radial",
            "simetria bilateral",
            "extremidade frontal",
            "cabeça definida",
            "cauda definida",
            "corpo segmentado",
            "tronco e membros",
            "corpo achatado",
            "corpo hidrodinâmico",
            "corpo flexível",
            "plano corporal refinado",
        ],
    },
    Cadeia {
        nome: "Voo",
        reinos: A,
        nec: N_VOO,
        ef: [(stat::VEL, 0.4), (stat::OSSOS, 0.1)],
        req: &[(C_MEMBROS as u8, 6, 5), (C_ESQUELETO as u8, 9, 8)],
        etapas: &[
            "membranas de planeio",
            "saltos longos",
            "planeio curto",
            "planeio longo",
            "asas rudimentares",
            "asas de batimento curto",
            "asas sustentadoras",
            "músculos de voo",
            "ossos ocos",
            "asas largas",
            "asas rápidas",
            "voo sustentado",
            "voo manobrável",
            "voo de longa distância",
        ],
    },
    Cadeia {
        nome: "Escavação",
        reinos: A,
        nec: N_ESCAVAR,
        ef: [(stat::RCALOR, 0.2), (stat::RFRIO, 0.2)],
        req: &[],
        etapas: &[
            "afastar sedimentos",
            "enterrar-se",
            "cavar tocas rasas",
            "patas de escavar",
            "garras de escavar",
            "tocas profundas",
            "túneis",
            "vida subterrânea",
        ],
    },
    Cadeia {
        nome: "Eletrorrecepção",
        reinos: A,
        nec: N_ESCURO,
        ef: [(stat::VISAO, 0.15), (stat::AGRESS, 0.1)],
        req: &[(C_NERVOSO as u8, 4, 2)],
        etapas: &[
            "sensor elétrico fraco",
            "eletrorrecepção passiva",
            "eletrorrecepção ativa",
            "campo elétrico próprio",
            "descargas curtas",
            "descargas defensivas",
            "eletrolocalização",
            "descarga forte",
        ],
    },
    Cadeia {
        nome: "Bioluminescência",
        reinos: A,
        nec: N_ESCURO,
        ef: [(stat::VISAO, 0.05), (stat::FERT, 0.1)],
        req: &[],
        etapas: &[
            "brilho fraco",
            "pontos luminosos",
            "luz de sinalização",
            "órgãos de luz",
            "isca luminosa",
            "padrões de luz",
            "luz de camuflagem",
            "bioluminescência avançada",
        ],
    },
    Cadeia {
        nome: "Vida em grupo",
        reinos: A,
        nec: N_SOCIAL,
        ef: [(stat::INTEL, 0.15), (stat::AGRESS, 0.15)],
        req: &[(C_NERVOSO as u8, 3, 3), (C_NERVOSO as u8, 8, 8)],
        etapas: &[
            "agrupamento",
            "cardume ou bando simples",
            "sinais de alarme",
            "coordenação do grupo",
            "caça em grupo",
            "divisão de tarefas",
            "hierarquia",
            "cuidado coletivo",
            "comunicação sonora",
            "cooperação estável",
            "cultura simples",
            "sociedade complexa",
        ],
    },
    Cadeia {
        nome: "Dormência",
        reinos: A,
        nec: N_TERMO,
        ef: [(stat::LONG, 0.3), (stat::RFRIO, 0.2)],
        req: &[],
        etapas: &[
            "repouso metabólico",
            "esconderijos",
            "dormência curta",
            "dormência sazonal",
            "hibernação",
            "estivação",
            "cistos resistentes",
            "dormência prolongada",
        ],
    },
    Cadeia {
        nome: "Equilíbrio de sais",
        reinos: A,
        nec: N_OSMO,
        ef: [(stat::FOLEGO, 0.15), (stat::RCALOR, 0.15)],
        req: &[],
        etapas: &[
            "tolerância a variações de sal",
            "controle de íons",
            "glândulas de sal",
            "rins primitivos",
            "retenção de água",
            "excreção concentrada",
            "equilíbrio estável",
            "osmorregulação completa",
        ],
    },
    Cadeia {
        nome: "Imunidade",
        reinos: A,
        nec: N_IMUNE,
        ef: [(stat::VIDA, 0.25), (stat::LONG, 0.2)],
        req: &[(C_CIRC as u8, 3, 5)],
        etapas: &[
            "defesa química",
            "células fagocitárias",
            "muco imune",
            "reconhecimento do estranho",
            "resposta inflamatória",
            "anticorpos simples",
            "memória imune",
            "órgãos imunes",
            "células especializadas",
            "resposta rápida",
            "imunidade adaptativa",
            "imunidade refinada",
        ],
    },
    Cadeia {
        nome: "Metabolismo",
        reinos: A,
        nec: N_METAB,
        ef: [(stat::ESTOMAGO, 0.2), (stat::VEL, 0.1)],
        req: &[],
        etapas: &[
            "metabolismo anaeróbio",
            "respiração aeróbica",
            "mitocôndrias eficientes",
            "reservas de energia",
            "digestão eficiente",
            "metabolismo flexível",
            "reserva de gordura",
            "uso eficiente do oxigênio",
            "jejum prolongado",
            "metabolismo acelerado",
            "controle hormonal",
            "metabolismo otimizado",
        ],
    },
    // ---------------- plantas ----------------
    Cadeia {
        nome: "Caule",
        reinos: P,
        nec: N_ALTURA,
        ef: [(stat::TAM, 0.8), (stat::COMPLEX, 0.05)],
        req: &[(C_VASOS as u8, 4, 6), (C_MADEIRA as u8, 3, 7), (C_MADEIRA as u8, 7, 11)],
        etapas: &[
            "caule pequeno e curto",
            "caule fino",
            "caule firme",
            "caule flexível",
            "caule mais alto",
            "caule ereto",
            "caule reforçado",
            "caule alto",
            "caule ramificado",
            "talo robusto",
            "haste longa",
            "haste forte",
            "caule muito alto",
            "tronco jovem",
        ],
    },
    Cadeia {
        nome: "Raízes",
        reinos: P,
        nec: N_SOLO,
        ef: [(stat::ESTOMAGO, 0.3), (stat::RCALOR, 0.2)],
        req: &[],
        etapas: &[
            "rizoides",
            "filamentos de fixação",
            "raiz primária",
            "raiz com pelos absorventes",
            "raízes laterais",
            "raiz pivotante",
            "raízes profundas",
            "rede de raízes",
            "raízes de sustentação",
            "raízes de armazenamento",
            "raízes profundas e largas",
            "sistema radicular completo",
        ],
    },
    Cadeia {
        nome: "Folhas",
        reinos: P,
        nec: N_FOLHA,
        ef: [(stat::FOTO, 0.6), (stat::COMPLEX, 0.05)],
        req: &[(C_CAULE as u8, 2, 3)],
        etapas: &[
            "talo laminar",
            "lâminas finas",
            "folhas simples",
            "folhas largas",
            "nervuras",
            "estômatos",
            "folhas coriáceas",
            "folhas compostas",
            "folhas com cera",
            "folhas de sol",
            "folhas de sombra",
            "folhas especializadas",
        ],
    },
    Cadeia {
        nome: "Vasos condutores",
        reinos: P,
        nec: N_ALTURA,
        ef: [(stat::TAM, 0.2), (stat::ESTOMAGO, 0.2)],
        req: &[(C_CAULE as u8, 3, 4), (C_RAIZES as u8, 3, 4)],
        etapas: &[
            "transporte por difusão",
            "células condutoras",
            "canais simples",
            "xilema primitivo",
            "floema primitivo",
            "vasos de xilema",
            "vasos de floema",
            "vasos longos",
            "pressão de raiz",
            "transpiração controlada",
            "condução eficiente",
            "sistema vascular completo",
        ],
    },
    Cadeia {
        nome: "Madeira",
        reinos: P,
        nec: N_ALTURA,
        ef: [(stat::OSSOS, -0.5), (stat::LONG, 0.5)],
        req: &[(C_VASOS as u8, 4, 4), (C_CAULE as u8, 5, 5), (C_VASOS as u8, 8, 9)],
        etapas: &[
            "parede celular reforçada",
            "paredes espessas",
            "fibras",
            "lignina fraca",
            "lignina firme",
            "madeira macia",
            "madeira dura",
            "anéis de crescimento",
            "casca fina",
            "casca grossa",
            "cerne resistente",
            "madeira de tronco alto",
        ],
    },
    Cadeia {
        nome: "Cutícula",
        reinos: P,
        nec: N_SECO,
        ef: [(stat::RCALOR, 0.35), (stat::VIDA, 0.05)],
        req: &[(C_FOLHAS as u8, 2, 3)],
        etapas: &[
            "película úmida",
            "cera fina",
            "cutícula",
            "cutícula espessa",
            "estômatos que fecham",
            "tecido anti-dessecação",
            "pelos refletores",
            "reserva de água",
            "tolerância à seca",
            "cutícula completa",
        ],
    },
    Cadeia {
        nome: "Copa",
        reinos: P,
        nec: N_ALTURA,
        ef: [(stat::FOTO, 0.3), (stat::TAM, 0.2)],
        req: &[(C_CAULE as u8, 5, 2), (C_FOLHAS as u8, 4, 3)],
        etapas: &[
            "ramos simples",
            "ramificação dupla",
            "ramos laterais",
            "ramos múltiplos",
            "copa rala",
            "copa média",
            "copa larga",
            "copa densa",
            "copa em camadas",
            "copa alta",
            "copa resistente ao vento",
            "copa completa",
        ],
    },
    Cadeia {
        nome: "Flores",
        reinos: P,
        nec: N_REPRO,
        ef: [(stat::FERT, 0.3), (stat::COMPLEX, 0.05)],
        req: &[(C_FOLHAS as u8, 3, 2)],
        etapas: &[
            "estruturas reprodutivas",
            "esporângios",
            "cones primitivos",
            "botões",
            "flores simples",
            "flores coloridas",
            "flores perfumadas",
            "flores atrativas",
            "flores especializadas",
            "inflorescências",
        ],
    },
    Cadeia {
        nome: "Sementes e frutos",
        reinos: P,
        nec: N_REPRO,
        ef: [(stat::FERT, 0.4), (stat::LONG, 0.1)],
        req: &[(C_FLORES as u8, 3, 3)],
        etapas: &[
            "esporos resistentes",
            "esporos grandes",
            "sementes primitivas",
            "sementes protegidas",
            "sementes com reserva",
            "sementes aladas",
            "sementes com ganchos",
            "frutos simples",
            "frutos carnosos",
            "dispersão por animais",
            "dormência da semente",
            "frutos especializados",
        ],
    },
    Cadeia {
        nome: "Defesas da planta",
        reinos: P,
        nec: N_DEFESA,
        ef: [(stat::VIDA, 0.3), (stat::OSSOS, -0.1)],
        req: &[],
        etapas: &[
            "tecido amargo",
            "toxinas leves",
            "pelos irritantes",
            "espinhos pequenos",
            "espinhos grandes",
            "látex",
            "resinas",
            "toxinas fortes",
            "defesas químicas",
            "defesa combinada",
        ],
    },
    Cadeia {
        nome: "Micorrizas",
        reinos: P,
        nec: N_SOLO,
        ef: [(stat::ESTOMAGO, 0.3), (stat::VIDA, 0.05)],
        req: &[(C_RAIZES as u8, 3, 2)],
        etapas: &[
            "contato com fungos",
            "troca de nutrientes",
            "hifas ao redor das raízes",
            "simbiose simples",
            "simbiose eficiente",
            "rede subterrânea",
            "troca de sinais",
            "simbiose completa",
        ],
    },
    Cadeia {
        nome: "Tolerância da planta",
        reinos: P,
        nec: N_TERMO,
        ef: [(stat::RFRIO, 0.3), (stat::RCALOR, 0.3)],
        req: &[(C_CUTICULA as u8, 3, 5)],
        etapas: &[
            "tolerância ao frio fraco",
            "tolerância ao calor",
            "folhas resistentes ao gelo",
            "anticongelante celular",
            "tolerância à seca",
            "tolerância ao sal",
            "dormência de inverno",
            "queda de folhas",
            "tolerância extrema",
            "adaptação completa",
        ],
    },
    // ---------------- fungos ----------------
    Cadeia {
        nome: "Hifas",
        reinos: F,
        nec: N_CACA,
        ef: [(stat::DECOMP, 0.3), (stat::TAM, 0.2)],
        req: &[],
        etapas: &[
            "filamentos simples",
            "filamentos ramificados",
            "hifas com septos",
            "hifas absorventes",
            "hifas penetrantes",
            "hifas rápidas",
            "hifas grossas",
            "feixes de hifas",
            "cordões de hifas",
            "hifas especializadas",
        ],
    },
    Cadeia {
        nome: "Micélio",
        reinos: F,
        nec: N_CACA,
        ef: [(stat::DECOMP, 0.3), (stat::ESTOMAGO, 0.2)],
        req: &[(C_HIFAS as u8, 3, 2)],
        etapas: &[
            "emaranhado de filamentos",
            "micélio fino",
            "micélio denso",
            "micélio extenso",
            "rede de nutrientes",
            "micélio comunicante",
            "micélio resistente",
            "micélio gigante",
            "micélio duradouro",
            "super-rede",
        ],
    },
    Cadeia {
        nome: "Enzimas digestivas",
        reinos: F,
        nec: N_CACA,
        ef: [(stat::DECOMP, 0.5), (stat::ESTOMAGO, 0.1)],
        req: &[(C_HIFAS as u8, 2, 3)],
        etapas: &[
            "enzimas básicas",
            "enzimas para açúcares",
            "enzimas para proteínas",
            "enzimas para celulose",
            "enzimas para quitina",
            "enzimas para lignina",
            "enzimas rápidas",
            "enzimas potentes",
            "ácidos digestivos",
            "digestão externa",
            "enzimas em cascata",
            "decomposição total",
        ],
    },
    Cadeia {
        nome: "Corpo de frutificação",
        reinos: F,
        nec: N_REPRO,
        ef: [(stat::FERT, 0.3), (stat::TAM, 0.2)],
        req: &[(C_MICELIO as u8, 3, 2)],
        etapas: &[
            "nódulos",
            "corpos pequenos",
            "chapéu simples",
            "chapéu com haste",
            "lamelas",
            "poros",
            "corpo de frutificação grande",
            "corpo carnoso",
            "corpo resistente",
            "corpo especializado",
        ],
    },
    Cadeia {
        nome: "Esporos",
        reinos: F,
        nec: N_REPRO,
        ef: [(stat::FERT, 0.4), (stat::LONG, 0.2)],
        req: &[(C_FRUTIF as u8, 2, 2)],
        etapas: &[
            "esporos simples",
            "esporos leves",
            "esporos abundantes",
            "esporos resistentes",
            "esporos pigmentados",
            "esporos aéreos",
            "esporos balísticos",
            "esporos de longa distância",
            "esporos em massa",
            "esporulação eficiente",
        ],
    },
    Cadeia {
        nome: "Simbioses do fungo",
        reinos: F,
        nec: N_METAB,
        ef: [(stat::ESTOMAGO, 0.3), (stat::VIDA, 0.1)],
        req: &[(C_MICELIO as u8, 2, 3)],
        etapas: &[
            "contato com algas",
            "líquen simples",
            "troca de nutrientes",
            "simbiose com plantas",
            "simbiose com animais",
            "simbiose estável",
            "cultivo de simbiontes",
            "simbiose complexa",
        ],
    },
    Cadeia {
        nome: "Defesas do fungo",
        reinos: F,
        nec: N_DEFESA,
        ef: [(stat::VIDA, 0.2), (stat::OSSOS, -0.1)],
        req: &[],
        etapas: &[
            "paredes de quitina",
            "pigmentos de proteção",
            "toxinas fúngicas",
            "antibióticos",
            "resistência a competidores",
            "defesa química completa",
        ],
    },
];

pub fn n_cadeias() -> usize {
    CADEIAS.len().min(NCAD)
}

/// a cadeia pode dar o próximo passo? (reino certo, ainda tem etapa, pré-requisitos cumpridos)
pub fn elegivel(cad: usize, reino: u8, et: &[u8; NCAD]) -> bool {
    if cad >= n_cadeias() {
        return false;
    }
    let c = &CADEIAS[cad];
    if c.reinos & (1u8 << reino.min(7)) == 0 {
        return false;
    }
    let atual = et[cad] as usize;
    if atual >= c.etapas.len() {
        return false;
    }
    let prox = (atual + 1) as u8;
    for &(outra, minimo, desde) in c.req.iter() {
        if prox >= desde && et[outra as usize] < minimo {
            return false;
        }
    }
    true
}

/// sorteia qual cadeia tenta avançar: quem mais precisa tem mais chance (mas todas têm alguma)
pub fn escolher_cadeia(reino: u8, et: &[u8; NCAD], ctx: &Ctx, u: f32) -> Option<(usize, f32)> {
    let mut pesos = [0.0f32; NCAD];
    let mut nec = [0.0f32; NCAD];
    let mut tot = 0.0f32;
    for i in 0..n_cadeias() {
        if !elegivel(i, reino, et) {
            continue;
        }
        let n = necessidade(CADEIAS[i].nec, ctx);
        nec[i] = n;
        pesos[i] = 0.03 + n * n;
        tot += pesos[i];
    }
    if tot <= 0.0 {
        return None;
    }
    let mut x = u.clamp(0.0, 0.999_999) * tot;
    for i in 0..n_cadeias() {
        if x < pesos[i] {
            return Some((i, nec[i]));
        }
        x -= pesos[i];
    }
    None
}

/// chance de a etapa seguinte acontecer numa tentativa: sobe com a necessidade, com a etapa
/// em que já está (momento) e com a preparação acumulada nas tentativas anteriores
pub fn p_avanco(etapa: u8, nec: f32, prep: f32, mutacao: f32) -> f32 {
    let base = 0.06 + 0.30 * nec.clamp(0.0, 1.2);
    let momento = 1.0 + 0.08 * etapa as f32;
    let prep_m = 1.0 + 1.2 * prep.clamp(0.0, 1.0);
    (base * momento * prep_m * (0.6 + 0.8 * mutacao.clamp(0.0, 1.0))).clamp(0.0, 0.9)
}

/// sobe uma etapa da cadeia e aplica o efeito dela nos status
pub fn aplicar_etapa(et: &mut [u8; NCAD], st: &mut [f32; 16], cad: usize) {
    if cad >= n_cadeias() {
        return;
    }
    let c = &CADEIAS[cad];
    if et[cad] as usize >= c.etapas.len() {
        return;
    }
    et[cad] += 1;
    let n = c.etapas.len() as f32;
    for &(s, tot) in c.ef.iter() {
        if tot != 0.0 {
            let i = (s as usize).min(15);
            st[i] = (st[i] + tot / n).clamp(0.0, 1.0);
        }
    }
}

/// quanto da cadeia já foi percorrido (0..1), contando a preparação da próxima etapa
pub fn progresso(et: &[u8; NCAD], pr: &[u8; NCAD], cad: usize) -> f32 {
    if cad >= n_cadeias() {
        return 0.0;
    }
    let n = CADEIAS[cad].etapas.len() as f32;
    ((et[cad] as f32) + (pr[cad] as f32) / 255.0 * 0.95).min(n) / n
}

pub fn nome_etapa(cad: usize, etapa: u8) -> &'static str {
    if cad >= n_cadeias() || etapa == 0 {
        return "nenhuma";
    }
    let e = CADEIAS[cad].etapas;
    e[(etapa as usize - 1).min(e.len() - 1)]
}

/// de onde o ser começa: o que as células já tinham vira a primeira etapa de cada cadeia
pub fn iniciais(comp: u16, reino: u8) -> Vec<(usize, u8)> {
    use crate::*;
    let mut v: Vec<(usize, u8)> = Vec::new();
    match reino {
        R_ANIMAL => {
            if comp & K_FLAGELO != 0 {
                v.push((C_NATACAO, 2));
            } else if comp & K_CILIOS != 0 {
                v.push((C_NATACAO, 1));
            }
            if comp & K_LUZ != 0 {
                v.push((C_OLHOS, 1));
            }
            if comp & K_MATRIZ != 0 {
                v.push((C_ESQUELETO, 1));
            }
            if comp & K_VESIC != 0 {
                v.push((C_DIGESTAO, 1));
            }
            if comp & K_ADESAO != 0 {
                v.push((C_SOCIAL, 0));
            }
            if comp & K_MITO != 0 {
                v.push((C_METAB, 2));
            }
            if comp & K_AGUA != 0 {
                v.push((C_OSMO, 1));
            }
            if comp & K_PAREDE != 0 {
                v.push((C_COBERTURA, 2));
            }
            if comp & K_NUCLEO != 0 {
                v.push((C_NERVOSO, 1));
            }
            v.push((C_FORMA, 1));
        }
        R_PLANTA => {
            v.push((C_CAULE, 1));
            if comp & K_CLORO != 0 {
                v.push((C_FOLHAS, 1));
            }
            if comp & K_PAREDE != 0 {
                v.push((C_MADEIRA, 1));
            }
            if comp & K_AGUA != 0 {
                v.push((C_TOLVEG, 1));
            }
            if comp & K_VESIC != 0 {
                v.push((C_DEFVEG, 1));
            }
            v.push((C_RAIZES, 1));
        }
        _ => {
            v.push((C_HIFAS, 1));
            if comp & K_VESIC != 0 {
                v.push((C_ENZIMAS, 1));
            }
            if comp & K_PAREDE != 0 {
                v.push((C_FUNGDEF, 1));
            }
        }
    }
    v
}

/// onde um animal consegue viver: 0 só na água, 1 anfíbio (beira d'água), 2 terra firme / ar
pub fn acesso_animal(et: &[u8; NCAD]) -> u8 {
    let resp = et[C_RESP];
    let memb = et[C_MEMBROS];
    let voo = et[C_VOO];
    if voo >= 5 || (resp >= 9 && memb >= 8) {
        2
    } else if resp >= 4 && memb >= 3 {
        1
    } else {
        0
    }
}

/// planta de terra firme (as de água são algas)
pub fn planta_terrestre(et: &[u8; NCAD]) -> bool {
    et[C_CUTICULA] >= 3 && et[C_RAIZES] >= 2
}

/// a planta acumulou o bastante para virar árvore?
pub fn vira_arvore(et: &[u8; NCAD]) -> bool {
    et[C_CAULE] >= 10 && et[C_MADEIRA] >= 6 && et[C_VASOS] >= 6 && et[C_RAIZES] >= 6 && et[C_COPA] >= 4
}

/// texto para o painel: as cadeias mais avançadas deste ser
pub fn texto_cadeias(reino: u8, et: &[u8; NCAD], pr: &[u8; NCAD], max_linhas: usize) -> String {
    let mut v: Vec<(f32, String)> = Vec::new();
    for i in 0..n_cadeias() {
        let c = &CADEIAS[i];
        if c.reinos & (1u8 << reino.min(7)) == 0 {
            continue;
        }
        if et[i] == 0 && pr[i] < 20 {
            continue;
        }
        let prog = progresso(et, pr, i);
        let tend = if et[i] as usize >= c.etapas.len() {
            String::new()
        } else {
            format!("  (preparando: {:.0}%)", pr[i] as f32 / 255.0 * 100.0)
        };
        v.push((
            prog,
            format!(
                "{}: {}/{} - {}{}",
                c.nome,
                et[i],
                c.etapas.len(),
                nome_etapa(i, et[i]),
                tend
            ),
        ));
    }
    v.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut s = String::new();
    for (_, l) in v.iter().take(max_linhas) {
        s.push_str(l);
        s.push('\n');
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::*;

    #[test]
    fn ids_e_nomes_batem() {
        assert!(n_cadeias() <= NCAD);
        assert_eq!(CADEIAS.len(), 46);
        assert_eq!(CADEIAS[C_OLHOS].nome, "Olhos");
        assert_eq!(CADEIAS[C_OLHOS].etapas.len(), 23);
        assert_eq!(CADEIAS[C_NATACAO].nome, "Natação");
        assert_eq!(CADEIAS[C_MEMBROS].nome, "Membros");
        assert_eq!(CADEIAS[C_ESQUELETO].nome, "Esqueleto");
        assert_eq!(CADEIAS[C_BOCA].nome, "Boca");
        assert_eq!(CADEIAS[C_DIGESTAO].nome, "Digestão");
        assert_eq!(CADEIAS[C_NERVOSO].nome, "Sistema nervoso");
        assert_eq!(CADEIAS[C_RESP].nome, "Respiração");
        assert_eq!(CADEIAS[C_CIRC].nome, "Circulação");
        assert_eq!(CADEIAS[C_COBERTURA].nome, "Cobertura do corpo");
        assert_eq!(CADEIAS[C_DEFESA].nome, "Defesas");
        assert_eq!(CADEIAS[C_FORMA].nome, "Forma do corpo");
        assert_eq!(CADEIAS[C_VOO].nome, "Voo");
        assert_eq!(CADEIAS[C_SOCIAL].nome, "Vida em grupo");
        assert_eq!(CADEIAS[C_METAB].nome, "Metabolismo");
        assert_eq!(CADEIAS[C_CAULE].nome, "Caule");
        assert_eq!(CADEIAS[C_RAIZES].nome, "Raízes");
        assert_eq!(CADEIAS[C_FOLHAS].nome, "Folhas");
        assert_eq!(CADEIAS[C_VASOS].nome, "Vasos condutores");
        assert_eq!(CADEIAS[C_MADEIRA].nome, "Madeira");
        assert_eq!(CADEIAS[C_CUTICULA].nome, "Cutícula");
        assert_eq!(CADEIAS[C_COPA].nome, "Copa");
        assert_eq!(CADEIAS[C_TOLVEG].nome, "Tolerância da planta");
        assert_eq!(CADEIAS[C_HIFAS].nome, "Hifas");
        assert_eq!(CADEIAS[C_FRUTIF].nome, "Corpo de frutificação");
        assert_eq!(CADEIAS[C_FUNGDEF].nome, "Defesas do fungo");
        // reinos coerentes com a posição
        for i in 0..=C_METAB {
            assert_eq!(CADEIAS[i].reinos, A, "{}", CADEIAS[i].nome);
        }
        for i in C_CAULE..=C_TOLVEG {
            assert_eq!(CADEIAS[i].reinos, P, "{}", CADEIAS[i].nome);
        }
        for i in C_HIFAS..=C_FUNGDEF {
            assert_eq!(CADEIAS[i].reinos, F, "{}", CADEIAS[i].nome);
        }
    }

    #[test]
    fn pre_requisitos_validos() {
        let total: usize = CADEIAS.iter().map(|c| c.etapas.len()).sum();
        assert!(total >= 450, "etapas={}", total);
        for c in CADEIAS.iter() {
            assert!(c.etapas.len() >= 6 && c.etapas.len() <= 255);
            for &(o, minimo, desde) in c.req.iter() {
                assert!((o as usize) < CADEIAS.len(), "{}", c.nome);
                assert!(minimo as usize <= CADEIAS[o as usize].etapas.len(), "{}", c.nome);
                assert!(desde as usize <= c.etapas.len(), "{}", c.nome);
                // a cadeia exigida precisa ser do mesmo reino
                assert_eq!(CADEIAS[o as usize].reinos & c.reinos, c.reinos, "{}", c.nome);
            }
            for &(s, _) in c.ef.iter() {
                assert!(s < 16);
            }
        }
    }

    #[test]
    fn elegibilidade_e_progresso() {
        let mut et = [0u8; NCAD];
        let mut st = [0.2f32; 16];
        assert!(elegivel(C_OLHOS, R_ANIMAL, &et));
        assert!(!elegivel(C_OLHOS, R_PLANTA, &et));
        // pernas precisam de esqueleto: sem ele, só as primeiras etapas
        for _ in 0..3 {
            assert!(elegivel(C_MEMBROS, R_ANIMAL, &et) || et[C_MEMBROS] >= 3);
            if elegivel(C_MEMBROS, R_ANIMAL, &et) {
                aplicar_etapa(&mut et, &mut st, C_MEMBROS);
            }
        }
        for _ in 0..30 {
            if elegivel(C_MEMBROS, R_ANIMAL, &et) {
                aplicar_etapa(&mut et, &mut st, C_MEMBROS);
            }
        }
        assert!(et[C_MEMBROS] < 16, "pernas sem esqueleto/natação não podem completar");
        assert!(st.iter().all(|x| *x >= 0.0 && *x <= 1.0));
        // olhos completam sozinhos
        for _ in 0..40 {
            if elegivel(C_OLHOS, R_ANIMAL, &et) {
                aplicar_etapa(&mut et, &mut st, C_OLHOS);
            }
        }
        assert_eq!(et[C_OLHOS], 23);
        assert!(st[stat::VISAO as usize] > 0.9);
    }

    #[test]
    fn necessidade_segue_o_ambiente() {
        let claro = Ctx { agua: 1.0, luz: 1.0, predacao: 0.8, escassez: 0.6, ..Default::default() };
        let escuro = Ctx { agua: 1.0, luz: 0.0, predacao: 0.8, escassez: 0.6, ..Default::default() };
        assert!(necessidade(N_VISAO, &claro) > necessidade(N_VISAO, &escuro) + 0.3);
        assert!(necessidade(N_ESCURO, &escuro) > necessidade(N_ESCURO, &claro));
        let costa = Ctx { raso: 1.0, terra: 0.0, ..Default::default() };
        let mar = Ctx { agua: 1.0, ..Default::default() };
        assert!(necessidade(N_AR, &costa) > necessidade(N_AR, &mar));
        // pressão sobe a chance
        let tranquilo = Ctx { agua: 1.0, luz: 1.0, ..Default::default() };
        assert!(necessidade(N_VISAO, &claro) > necessidade(N_VISAO, &tranquilo));
    }

    #[test]
    fn chance_cresce_com_etapa_e_preparacao() {
        let a = p_avanco(0, 0.5, 0.0, 0.4);
        let b = p_avanco(10, 0.5, 0.0, 0.4);
        let c = p_avanco(10, 0.5, 1.0, 0.4);
        assert!(a < b && b < c);
        assert!(p_avanco(5, 0.0, 0.0, 0.4) < p_avanco(5, 1.0, 0.0, 0.4));
        assert!(p_avanco(22, 1.5, 1.0, 1.0) <= 0.9);
    }

    #[test]
    fn cadeia_escolhida_acompanha_a_necessidade() {
        let et = [0u8; NCAD];
        let claro = Ctx { agua: 1.0, luz: 1.0, predacao: 1.0, escassez: 1.0, ..Default::default() };
        let mut olhos = 0;
        for k in 0..2000 {
            if let Some((c, _)) = escolher_cadeia(R_ANIMAL, &et, &claro, k as f32 / 2000.0) {
                if c == C_OLHOS {
                    olhos += 1;
                }
                assert!(CADEIAS[c].reinos & A != 0);
            }
        }
        assert!(olhos > 120, "olhos={}", olhos);
        // planta nunca sorteia cadeia de animal
        for k in 0..200 {
            if let Some((c, _)) = escolher_cadeia(R_PLANTA, &et, &claro, k as f32 / 200.0) {
                assert!(CADEIAS[c].reinos & P != 0);
            }
        }
    }

    #[test]
    fn habitat_depende_das_cadeias() {
        let mut et = [0u8; NCAD];
        assert_eq!(acesso_animal(&et), 0);
        et[C_RESP] = 4;
        et[C_MEMBROS] = 3;
        assert_eq!(acesso_animal(&et), 1);
        et[C_RESP] = 9;
        et[C_MEMBROS] = 8;
        assert_eq!(acesso_animal(&et), 2);
        let mut p = [0u8; NCAD];
        assert!(!planta_terrestre(&p));
        p[C_CUTICULA] = 3;
        p[C_RAIZES] = 2;
        assert!(planta_terrestre(&p));
        assert!(!vira_arvore(&p));
        p[C_CAULE] = 10;
        p[C_MADEIRA] = 6;
        p[C_VASOS] = 6;
        p[C_RAIZES] = 6;
        p[C_COPA] = 4;
        assert!(vira_arvore(&p));
    }

    #[test]
    fn iniciais_vem_das_celulas() {
        let a = iniciais(K_FLAGELO | K_LUZ, R_ANIMAL);
        assert!(a.contains(&(C_NATACAO, 2)));
        assert!(a.contains(&(C_OLHOS, 1)));
        let p = iniciais(K_CLORO, R_PLANTA);
        assert!(p.contains(&(C_CAULE, 1)));
        assert!(p.contains(&(C_FOLHAS, 1)));
        let t = texto_cadeias(R_ANIMAL, &[0u8; NCAD], &[0u8; NCAD], 5);
        assert!(t.is_empty());
    }
}
