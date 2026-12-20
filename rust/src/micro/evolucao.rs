//! Evolução: organelas, listas grandes progressivas de adaptação, meio de origem
//! e a regra que transforma uma colônia em animal (20 células) ou planta (15).
use super::*;

pub const N_ORG: usize = 11;
pub const NOMES_ORG: [&str; N_ORG] = [
    "Núcleo", "Parede Celular", "Matriz Extracelular", "Moléculas de Adesão", "Cloroplastos",
    "Mitocôndrias", "Flagelo", "Cílios", "Receptores de Luz", "Vesículas Secretórias", "Armazenamento de Água",
];
pub const O_NUCLEO: usize = 0;
pub const O_PAREDE: usize = 1;
pub const O_MATRIZ: usize = 2;
pub const O_ADESAO: usize = 3;
pub const O_CLORO: usize = 4;
pub const O_MITO: usize = 5;
pub const O_FLAG: usize = 6;
pub const O_CILIO: usize = 7;
pub const O_LUZ: usize = 8;
pub const O_VESIC: usize = 9;
pub const O_AGUA: usize = 10;
pub const N_MEIO: usize = 5;
pub const NOMES_MEIO: [&str; N_MEIO] = ["Água", "Ácido sulfúrico", "Amônia líquida", "Metano líquido", "Salmoura"];
pub const REQ_ANIMAL: u16 = 20;
pub const REQ_PLANTA: u16 = 15;
const TODOS: u8 = 0x1F;
const M_AGUA: u8 = 1;
const M_ACIDO: u8 = 2;
const M_AMONIA: u8 = 4;
const M_METANO: u8 = 8;
const M_SAL: u8 = 16;

pub struct Traco {
    pub nome: &'static str,
    pub gene: usize,
    pub efeito: f32,
    /// 0 = qualquer linhagem, 1 = só linhagem animal, 2 = só linhagem vegetal
    pub linha: u8,
    /// meios em que esse traço faz sentido (bit por meio)
    pub meios: u8,
    pub estagios: &'static [&'static str],
}

pub const NTR: usize = 18;
pub static TRACOS: [Traco; NTR] = [
    Traco { nome: "Olho", gene: G_VISAO, efeito: 0.06, linha: 1, meios: TODOS, estagios: &[
        "proteína sensível à luz", "opsina instável", "opsina estável", "mancha de pigmento", "mancha escura dupla",
        "ocelo plano", "células fotorreceptoras agrupadas", "cálice raso", "cálice fundo", "abertura estreita",
        "olho de orifício", "câmara com fluido", "membrana transparente", "córnea primitiva", "proto-cristalino",
        "cristalino gelatinoso", "cristalino focal", "íris rudimentar", "pupila contrátil", "retina em camadas",
        "nervo óptico", "visão de contraste", "olho completo"] },
    Traco { nome: "Locomoção", gene: G_VEL, efeito: 0.05, linha: 1, meios: TODOS, estagios: &[
        "contração aleatória", "pulsos de membrana", "pseudópode", "pseudópode coordenado", "batida rítmica",
        "células contráteis", "fibras de actina", "faixa muscular", "músculo em anel", "ondulação do corpo",
        "nadadeira de pele", "apêndice curto", "apêndice articulado", "par de patas", "marcha coordenada",
        "tendões", "locomoção eficiente", "corrida rápida"] },
    Traco { nome: "Sistema nervoso", gene: G_INTEL, efeito: 0.05, linha: 1, meios: TODOS, estagios: &[
        "sinal químico", "canal iônico", "potencial elétrico", "célula excitável", "neurônio solto", "rede nervosa difusa",
        "sinapse química", "anel nervoso", "cordão nervoso", "gânglio", "gânglios pareados", "cefalização",
        "proto-cérebro", "memória curta", "aprendizado por reforço", "cérebro lobado", "memória longa", "curiosidade dirigida"] },
    Traco { nome: "Boca e digestão", gene: G_ESTOMAGO, efeito: 0.06, linha: 1, meios: TODOS, estagios: &[
        "vacúolo digestivo", "enzimas externas", "invaginação", "cavidade gástrica", "abertura única", "anel muscular na boca",
        "tubo digestivo", "boca e ânus separados", "glândula digestiva", "estômago muscular", "intestino dobrado",
        "flora interna", "dentículos", "mandíbula rudimentar", "mandíbula articulada", "dentes"] },
    Traco { nome: "Respiração", gene: G_FOLEGO, efeito: 0.06, linha: 0, meios: TODOS, estagios: &[
        "difusão pela membrana", "pigmento transportador", "proteína de oxigênio", "superfície dobrada", "fendas finas",
        "brânquia simples", "brânquia ramificada", "fluxo contínuo", "pigmento eficiente", "reserva de gás",
        "bexiga de gás", "pulmão primitivo", "respiração dupla", "pulmão eficiente"] },
    Traco { nome: "Esqueleto", gene: G_FRAG, efeito: 0.05, linha: 1, meios: TODOS, estagios: &[
        "citoesqueleto reforçado", "espículas", "rede de espículas", "cartilagem difusa", "bastão rígido", "notocorda",
        "placas minerais", "carapaça fina", "carapaça segmentada", "vértebras", "ossos ocos", "ossos densos",
        "articulações", "esqueleto completo", "esqueleto leve"] },
    Traco { nome: "Ataque", gene: G_AGRES, efeito: 0.03, linha: 1, meios: TODOS, estagios: &[
        "toxina leve", "vesícula tóxica", "filamento pegajoso", "célula urticante", "tentáculo", "espinho",
        "garra mole", "garra dura", "mordida", "veneno", "emboscada", "predador completo"] },
    Traco { nome: "Pele e defesa", gene: G_VIDA, efeito: 0.06, linha: 0, meios: TODOS, estagios: &[
        "membrana dupla", "glicocálice", "muco protetor", "camada externa", "epiderme", "queratina primitiva",
        "escamas finas", "escamas sobrepostas", "couro", "regeneração da pele", "camuflagem de cor", "couraça"] },
    Traco { nome: "Reprodução", gene: G_FERT, efeito: 0.04, linha: 0, meios: TODOS, estagios: &[
        "divisão assimétrica", "divisão sincronizada", "esporo", "gameta", "dois sexos", "corte química",
        "ovo mole", "ovo com reserva", "cuidado com a cria", "ninhada grande", "reprodução tardia"] },
    Traco { nome: "Fotossíntese", gene: G_FOTO, efeito: 0.07, linha: 2, meios: TODOS, estagios: &[
        "pigmento captador", "tilacoide simples", "pilha de tilacoides", "clorofila eficiente", "pigmento auxiliar",
        "fixação de carbono", "ciclo noturno", "folha unicelular", "lâmina foliar", "nervura", "estômato",
        "folha larga", "copa"] },
    Traco { nome: "Caule", gene: G_TAM, efeito: 0.05, linha: 2, meios: TODOS, estagios: &[
        "filamento", "talo", "caule mole", "caule ereto", "tecido de sustentação", "lignina", "vasos condutores",
        "caule lenhoso", "casca", "anéis de crescimento", "tronco", "galhos", "tronco grosso (árvore)"] },
    Traco { nome: "Raiz", gene: G_EFIC, efeito: 0.05, linha: 2, meios: TODOS, estagios: &[
        "rizoide", "fixação no fundo", "pelos absorventes", "raiz curta", "raiz ramificada", "associação com fungos",
        "raiz profunda", "reserva na raiz", "raiz pivotante", "raiz aérea"] },
    Traco { nome: "Semente", gene: G_REGEN, efeito: 0.05, linha: 2, meios: TODOS, estagios: &[
        "esporo seco", "cápsula", "semente mole", "semente com casca", "semente alada", "semente resistente", "banco de sementes"] },
    Traco { nome: "Longevidade", gene: G_LONGEV, efeito: 0.05, linha: 0, meios: TODOS, estagios: &[
        "reparo de DNA", "telômero estável", "antioxidante", "autofagia", "células-tronco", "regeneração", "reparo tecidual",
        "crescimento lento", "quiescência"] },
    Traco { nome: "Vida em água doce", gene: G_REGEN, efeito: 0.05, linha: 0, meios: M_AGUA, estagios: &[
        "vacúolo contrátil", "bomba de íons", "rim primitivo", "pele impermeável", "controle osmótico total", "beber pouco"] },
    Traco { nome: "Vida em ácido", gene: G_TEMP, efeito: 0.06, linha: 0, meios: M_ACIDO, estagios: &[
        "membrana de éter", "bomba de prótons", "proteínas ácido-estáveis", "parede de enxofre", "metabolismo de sulfato",
        "carapaça mineral ácida", "respiração de enxofre"] },
    Traco { nome: "Vida em amônia", gene: G_TEMP, efeito: 0.06, linha: 0, meios: M_AMONIA, estagios: &[
        "membrana fria", "proteínas de amônia", "anticongelante", "metabolismo de nitrogênio", "sangue de amônia"] },
    Traco { nome: "Vida em metano", gene: G_METAB, efeito: 0.04, linha: 0, meios: M_METANO, estagios: &[
        "azotossomo", "membrana apolar", "metabolismo criogênico", "química de acetileno", "vida ultra lenta", "repouso longo"] },
    Traco { nome: "Vida em salmoura", gene: G_FOLEGO, efeito: 0.05, linha: 0, meios: M_SAL, estagios: &[
        "soluto compatível", "bomba de sal", "glândula de sal", "pele salina", "osmorregulação total", "tolerância extrema"] },
];

#[inline]
pub fn org_tem(c: &Cel, o: usize) -> bool {
    c.org & (1u16 << o) != 0
}

/// Ganha uma organela (por mutação ou por endossimbiose). Plantas não ganham peças de animal.
pub fn ganhar_org(c: &mut Cel, o: usize) -> bool {
    if o >= N_ORG || org_tem(c, o) {
        return false;
    }
    if c.planta && (o == O_FLAG || o == O_CILIO) {
        return false;
    }
    c.org |= 1u16 << o;
    match o {
        O_NUCLEO => { c.g[G_INTEL] += 0.1; }
        O_PAREDE => { c.g[G_FRAG] -= 0.25; c.g[G_VEL] -= 0.05; }
        O_MATRIZ => { c.g[G_VIDA] += 0.2; }
        O_ADESAO => { c.g[G_SOCIAL] += 0.3; }
        O_CLORO => { c.g[G_FOTO] += 0.4; }
        O_MITO => { c.g[G_EFIC] += 0.3; c.g[G_METAB] += 0.1; }
        O_FLAG => { c.g[G_VEL] += 0.3; }
        O_CILIO => { c.g[G_VEL] += 0.15; c.g[G_ESTOMAGO] += 0.1; }
        O_LUZ => { c.g[G_VISAO] += 0.3; }
        O_VESIC => { c.g[G_AGRES] += 0.03; c.g[G_REGEN] += 0.1; }
        O_AGUA => { c.g[G_ESTOMAGO] += 0.2; c.g[G_FOLEGO] += 0.1; }
        _ => {}
    }
    limites(&mut c.g);
    true
}

/// Uma tentativa de avançar um traço da lista grande. Quanto mais passos já tem, maior a chance do próximo.
pub fn evoluir_tracos(c: &mut Cel, rng: &mut Rng, forca: f32) {
    let t = rng.i(NTR);
    let tr = &TRACOS[t];
    if tr.meios & (1u8 << c.meio.min(4)) == 0 {
        return; // nunca sentiu esse meio: não pode evoluir para ele
    }
    if tr.linha == 1 && c.planta {
        return;
    }
    if tr.linha == 2 && !org_tem(c, O_CLORO) {
        return;
    }
    let est = c.prog[t] as usize;
    if est >= tr.estagios.len() {
        return;
    }
    // colônias maiores testam mais combinações e evoluem um pouco mais rápido
    let colonia = 1.0 + (c.ncel as f32).min(20.0) * 0.03;
    let p = (0.05 * forca * (1.0 + 0.3 * est as f32) * colonia).min(0.6);
    if rng.f() < p {
        c.prog[t] += 1;
        c.g[tr.gene] += tr.efeito;
        limites(&mut c.g);
    }
}

/// Mutação de organela: rara, com Moléculas de Adesão um pouco mais comum (porta para multicelular).
pub fn mutar_org(c: &mut Cel, rng: &mut Rng, forca: f32) {
    if rng.f() < 0.006 * forca {
        ganhar_org(c, O_ADESAO);
    } else if rng.f() < 0.012 * forca {
        let o = rng.i(N_ORG);
        ganhar_org(c, o);
    }
}

/// Quantos campos extras o save guarda por célula (organelas, colônia, meio e os passos dos traços).
pub const EXTRA: usize = 5 + NTR;

impl MicroMundo {
    /// Duas células com Moléculas de Adesão se grudam: a colônia cresce e as organelas se somam.
    pub fn fundir(&mut self, i: usize) {
        let c = self.cel[i].clone();
        if c.org & (1u16 << O_ADESAO) == 0 || c.promovida {
            return;
        }
        let raio = c.raio();
        let (x0, x1, y0, y1) = faixa(c.x, c.y, raio + 60.0);
        let mut alvo: Option<usize> = None;
        'busca: for yy in y0..=y1 {
            for xx in x0..=x1 {
                for &kk in self.gc[yy * GW + xx].iter() {
                    let kk = kk as usize;
                    if kk == i {
                        continue;
                    }
                    let o = &self.cel[kk];
                    if !o.viva || o.promovida || o.org & (1u16 << O_ADESAO) == 0 || o.meio != c.meio {
                        continue;
                    }
                    let dx = o.x - c.x;
                    let dy = o.y - c.y;
                    let cont = raio + o.raio();
                    if dx * dx + dy * dy < cont * cont && (c.ncel > o.ncel || (c.ncel == o.ncel && c.id < o.id)) {
                        alvo = Some(kk);
                        break 'busca;
                    }
                }
            }
        }
        let kk = match alvo {
            Some(k) => k,
            None => return,
        };
        let mut c = c;
        let o = self.cel[kk].clone();
        if c.ncel == 1 {
            // cloroplasto antes de ser multicelular = linhagem vegetal
            c.planta = c.org & (1u16 << O_CLORO) != 0 || o.org & (1u16 << O_CLORO) != 0;
        }
        self.cel[kk].viva = false;
        c.ncel = c.ncel.saturating_add(o.ncel);
        c.org |= o.org;
        if c.planta {
            c.org &= !((1u16 << O_FLAG) | (1u16 << O_CILIO));
        }
        for t in 0..NTR {
            c.prog[t] = c.prog[t].max(o.prog[t]);
        }
        for t in 0..NT {
            c.inv[t] += o.inv[t];
        }
        c.energia = (c.energia + o.energia).min(c.cap_energia());
        c.vida = (c.vida + o.vida * 0.5).min(c.vida_max());
        self.cel[i] = c;
    }
}
