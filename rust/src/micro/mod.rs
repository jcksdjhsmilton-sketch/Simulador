//! Mundo microscópico 2D, dividido em arquivos pequenos: tipos, base, núcleo, IA (ia), pensamento e
//! textos (vida), interação, evolução (organelas e listas grandes), edição pelo menu e a ponte com o Godot.
//! Aqui ficam as constantes e a célula; os outros arquivos entram por `pub use`.
pub use godot::prelude::*;

pub mod base;
pub mod edicao;
pub mod evolucao;
pub mod ia;
pub mod interacao;
pub mod nucleo;
pub mod ponte;
pub mod tipos;
pub mod vida;

pub use base::*;
pub use edicao::*;
pub use evolucao::*;
pub use nucleo::*;
pub use tipos::*;

pub const NT: usize = 5; // tipos de molécula (cores)
pub const NG: usize = 24; // genes (lista de status)
pub const LARG: f32 = 2400.0;
pub const ALT: f32 = 1500.0;
pub const MAX_MOL: usize = 3200;
pub const MAX_CEL: usize = 420;
pub const R_BASE: f32 = 30.0;
pub const R_MOL: f32 = 3.2;
pub const GRADE: f32 = 80.0;
pub const GW: usize = 30;
pub const GH: usize = 19;
pub const DPI: f32 = std::f32::consts::TAU;
pub const MPI: f32 = std::f32::consts::PI;
// cota do estoque da célula por cor (rosa, amarela, azul, branca, verde)
pub const SHARE: [f32; NT] = [0.34, 0.30, 0.16, 0.06, 0.14];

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
// segunda lista: o tipo de erro de cópia
pub const NOMES_MUT: [&str; 6] = ["pontual", "deslocamento", "inversão", "duplicação", "deleção", "silenciosa"];
pub const NOMES_COR: [&str; NT] = ["rosa", "amarela", "azul", "branca", "verde"];
pub const PALETA: [[f32; 3]; NT] = [
    [1.0, 0.6, 0.65],
    [0.95, 0.8, 0.3],
    [0.55, 0.65, 0.8],
    [1.0, 1.0, 1.0],
    [0.7, 0.82, 0.4],
];

#[derive(Clone)]
pub struct Cel {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub ang: f32,
    pub g: [f32; NG],
    pub inv: [f32; NT],
    pub energia: f32,
    pub vida: f32,
    pub m: f32,
    pub idade: f32,
    pub div: f32,
    pub geracao: u32,
    pub n_mut: u32,
    pub estado: u8,
    pub viva: bool,
    pub tem_alvo: bool,
    pub alvo_x: f32,
    pub alvo_y: f32,
    pub tem_mem: bool,
    pub mem_x: f32,
    pub mem_y: f32,
    pub pensar: f32,
    pub acum_ex: f32,
    pub ult_gene: u8,
    pub ult_tipo: u8,
    pub ult_antes: f32,
    pub ult_depois: f32,
    /// organelas (um bit por item da lista de 11)
    pub org: u16,
    /// quantas células juntas formam este corpo (1 = unicelular)
    pub ncel: u16,
    /// linhagem vegetal (teve cloroplasto antes de virar multicelular)
    pub planta: bool,
    /// meio líquido em que a linhagem nasceu
    pub meio: u8,
    pub promovida: bool,
    /// etapa atual de cada lista grande de adaptação
    pub prog: [u8; NTR],
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn roda_e_desenha() {
        let mut w = MicroMundo::novo(7);
        for i in 0..6 {
            assert!(w.criar_celula(300.0 + 120.0 * i as f32, 500.0));
        }
        for _ in 0..300 {
            w.avancar(0.5);
        }
        assert!(w.mol.len() <= MAX_MOL + 600);
        assert!(w.cel.len() <= MAX_CEL);
        assert_eq!(w.render_mol(0.0, 0.0, LARG, ALT).len() % (12 * 64), 0);
        assert_eq!(w.render_cel(0.0, 0.0, LARG, ALT).len() % (16 * 64), 0);
        assert_eq!(w.render_int(0.0, 0.0, LARG, ALT).len() % (12 * 64), 0);
        assert!(!w.resumo().is_empty());
    }

    #[test]
    fn divide_e_sempre_muta() {
        let mut w = MicroMundo::novo(3);
        w.criar_celula(1200.0, 750.0);
        for k in 0..900usize {
            w.mol.push(Mol {
                x: 1200.0 + ((k % 30) as f32 - 15.0) * 7.0,
                y: 750.0 + ((k / 30) as f32 - 15.0) * 7.0,
                vx: 0.0,
                vy: 0.0,
                t: (k % 3) as u8,
                ativa: true,
            });
        }
        let mut visto = false;
        for _ in 0..3000 {
            w.avancar(0.1);
            if let Some(c) = w.cel.iter().find(|c| c.geracao >= 1) {
                assert!(c.n_mut >= 1, "filha sem mutação");
                visto = true;
                break;
            }
        }
        assert!(visto, "nenhuma divisão: {}", w.resumo());
    }

    #[test]
    fn salva_e_carrega_com_organelas() {
        let mut w = MicroMundo::novo(11);
        w.criar_celula(800.0, 600.0);
        w.cel[0].org |= 1 << O_MITO;
        w.cel[0].prog[2] = 4;
        for _ in 0..50 {
            w.avancar(0.5);
        }
        let d = w.exportar();
        let mut u = MicroMundo::novo(11);
        assert!(u.importar(&d));
        assert_eq!(u.cel.len(), w.cel.len());
        assert_eq!(u.mol.len(), w.mol.len());
        if let Some(c) = u.cel.iter().find(|c| c.prog[2] == 4) {
            assert!(org_tem(c, O_MITO));
        }
    }

    #[test]
    fn mutacao_muda_genes() {
        let mut rng = Rng::novo(5);
        let base = genes_base(&mut rng);
        let mut mudou = 0;
        for _ in 0..200 {
            let mut g = base;
            mutar(&mut g, &mut rng, 1.0);
            if distancia_genes(&base, &g) > 0.0 {
                mudou += 1;
            }
        }
        assert!(mudou > 150);
    }

    #[test]
    fn meio_de_origem_manda() {
        let mut rng = Rng::novo(1);
        let mut c = Cel::nova(1, 0.0, 0.0, genes_base(&mut rng), 0.0);
        c.meio = 1; // ácido sulfúrico
        let agua = TRACOS.iter().position(|t| t.nome == "Vida em água doce").unwrap();
        let acido = TRACOS.iter().position(|t| t.nome == "Vida em ácido").unwrap();
        for _ in 0..30000 {
            evoluir_tracos(&mut c, &mut rng, 1.0);
        }
        assert_eq!(c.prog[agua], 0, "célula do ácido não pode evoluir traço de água");
        assert!(c.prog[acido] > 0, "traço do próprio meio deveria evoluir");
    }

    #[test]
    fn lista_progressiva_acelera() {
        // quem já tem passos avançados tem mais chance do próximo
        let mut rng = Rng::novo(2);
        let mut a = Cel::nova(1, 0.0, 0.0, genes_base(&mut rng), 0.0);
        let mut b = a.clone();
        b.prog = [8; NTR];
        let (mut ga, mut gb) = (0u32, 0u32);
        for _ in 0..20000 {
            let (pa, pb) = (a.prog, b.prog);
            evoluir_tracos(&mut a, &mut rng, 1.0);
            evoluir_tracos(&mut b, &mut rng, 1.0);
            ga += (0..NTR).filter(|&t| a.prog[t] > pa[t]).count() as u32;
            gb += (0..NTR).filter(|&t| b.prog[t] > pb[t]).count() as u32;
            a.prog = [0; NTR];
            b.prog = [8; NTR];
        }
        assert!(gb > ga, "mais passos deveriam evoluir mais fácil ({} vs {})", gb, ga);
    }

    #[test]
    fn colonia_de_20_vira_animal() {
        let mut w = MicroMundo::novo(9);
        w.criar_celula(1200.0, 750.0);
        w.cel[0].org |= 1 << O_ADESAO;
        w.cel[0].ncel = REQ_ANIMAL;
        w.avancar(0.5);
        assert!(w.promocoes.contains(&2), "deveria virar animal");
    }

    #[test]
    fn colonia_vegetal_de_15_vira_planta() {
        let mut w = MicroMundo::novo(9);
        w.criar_celula(1200.0, 750.0);
        w.cel[0].org |= (1 << O_ADESAO) | (1 << O_CLORO);
        w.cel[0].planta = true;
        w.cel[0].ncel = REQ_PLANTA;
        w.avancar(0.5);
        assert!(w.promocoes.contains(&3), "deveria virar planta");
    }

    #[test]
    fn duas_celulas_com_adesao_se_juntam() {
        let mut w = MicroMundo::novo(4);
        w.criar_celula(1200.0, 750.0);
        w.criar_celula(1215.0, 750.0);
        for c in w.cel.iter_mut() {
            c.org |= 1 << O_ADESAO;
        }
        w.avancar(0.2);
        assert!(w.cel.iter().any(|c| c.viva && c.ncel == 2), "as células deveriam se juntar");
    }

    #[test]
    fn menu_edita_celula_e_desenha_organelas() {
        let mut w = MicroMundo::novo(5);
        w.criar_celula(1200.0, 750.0);
        w.cel[0].meio = 0;
        w.cel[0].planta = false;
        let id = w.cel[0].id;
        assert_eq!(w.alternar_org(id, O_MITO), 1);
        assert!(org_tem(&w.cel[0], O_MITO));
        assert_eq!(w.alternar_org(id, O_MITO), 0);
        assert!(!org_tem(&w.cel[0], O_MITO));
        // lista do olho (linha animal, qualquer meio)
        assert_eq!(w.mudar_traco(id, 0, 3), 3);
        assert_eq!(w.cel[0].prog[0], 3);
        assert_eq!(w.mudar_traco(id, 0, -10), 0);
        // traço de ácido não entra numa célula que nasceu na água
        let acido = TRACOS.iter().position(|t| t.nome == "Vida em ácido").unwrap();
        assert_eq!(w.mudar_traco(id, acido, 1), -1);
        assert_eq!(w.mudar_colonia(id, 5), 6);
        assert!(org_tem(&w.cel[0], O_ADESAO));
        for o in 0..N_ORG {
            if !org_tem(&w.cel[0], o) {
                w.alternar_org(id, o);
            }
        }
        let b = w.render_org(0.0, 0.0, LARG, ALT);
        assert_eq!(b.len() % (16 * 64), 0);
        assert!(b.iter().any(|v| *v != 0.0));
        assert_eq!(w.render_cel_v2(0.0, 0.0, LARG, ALT).len() % (16 * 64), 0);
        assert_eq!(w.dados_celula(id).len(), 8);
    }
}
