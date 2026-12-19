//! Evolução do Simulador: as "big lists" (aleatoriedade controlada).
//!
//! - `comp`: os 11 componentes celulares (núcleo, parede, adesão, cloroplasto...) e a endossimbiose
//! - `inov`: a lista grande de inovações (mutações) que uma célula pode ganhar, com requisitos
//! - `cadeias`: cadeias de adaptação de animais, plantas e fungos (olhos com 23 etapas etc.)
//! - `grad`: o registro de uma colônia que "se formou" e vai do mundo microscópico para o 3D
//! Rust puro, sem Godot: usado pelas DLLs core e micro.

pub mod cadeias;
pub mod comp;
pub mod gene;
pub mod grad;
pub mod inov;
pub mod rng;

pub use rng::Rng;
