//! DLL do catálogo de possibilidades (Genesis): consulta o catálogo para a interface.
#![allow(dead_code)]
use godot::prelude::*;

struct GenesisExt;

#[gdextension]
unsafe impl ExtensionLibrary for GenesisExt {}

#[derive(GodotClass)]
#[class(init)]
struct Genesis {
    _v: u8,
}

#[godot_api]
impl Genesis {
    #[func]
    fn total(&self) -> i64 {
        catalogo::total() as i64
    }

    #[func]
    fn contar(&self, cat: i32) -> i64 {
        catalogo::contar(cat.clamp(0, catalogo::N_CAT as i32 - 1) as u8) as i64
    }

    #[func]
    fn nome(&self, id: i64) -> GString {
        let i = id.clamp(0, catalogo::total() as i64 - 1) as u16;
        GString::from(catalogo::item(i).nome.as_str())
    }

    #[func]
    fn cor(&self, id: i64) -> Color {
        let i = id.clamp(0, catalogo::total() as i64 - 1) as u16;
        let c = catalogo::item(i).cor;
        Color::from_rgb(c[0], c[1], c[2])
    }

    #[func]
    fn resumo(&self) -> GString {
        let mut s = format!("Catálogo de possibilidades: {}", catalogo::total());
        for c in 0..catalogo::N_CAT {
            s += &format!(" | {} {}", catalogo::NOMES_CAT[c], catalogo::contar(c as u8));
        }
        GString::from(s.as_str())
    }

    /// sabor sorteado para uma seed (a DLL core usa o mesmo sorteio)
    #[func]
    fn sabor_texto(&self, seed: i64, temp_alvo: f32) -> GString {
        let s = catalogo::Sabor::sortear(seed as u64, temp_alvo);
        GString::from(s.resumo().as_str())
    }
}

#[cfg(test)]
mod testes {
    #[test]
    fn catalogo_acessivel() {
        assert!(catalogo::total() > 400);
    }
}
