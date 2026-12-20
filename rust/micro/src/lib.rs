//! DLL do mundo microscópico (MicroSim). O código da simulação fica em rust/src/micro/ (arquivos pequenos).
#![allow(dead_code)]
use godot::prelude::*;

#[path = "../../src/micro/mod.rs"]
mod micro;

struct MicroExt;

#[gdextension]
unsafe impl ExtensionLibrary for MicroExt {}
