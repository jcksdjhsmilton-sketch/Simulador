//! Mundo microscópico 2D, dividido em arquivos pequenos: tipos, base, núcleo, IA,
//! interação, evolução (organelas e listas grandes) e a ponte com o Godot.
//! O Rust junta tudo na compilação; o comportamento é o mesmo do arquivo único.
pub mod base;
pub mod evolucao;
pub mod ia;
pub mod interacao;
pub mod nucleo;
pub mod ponte;
pub mod tipos;
