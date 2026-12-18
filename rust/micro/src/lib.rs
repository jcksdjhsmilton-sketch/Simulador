//! DLL do mundo microscópico (MicroSim). O código da simulação fica em rust/src/micro.rs.
#![allow(dead_code)]
use godot::prelude::*;

#[path = "../../src/micro.rs"]
mod micro;

struct MicroExt;

#[gdextension]
unsafe impl ExtensionLibrary for MicroExt {}
