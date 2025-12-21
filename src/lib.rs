use godot::prelude::*;

pub mod component_state;
pub mod components;

struct GdView;

#[gdextension]
unsafe impl ExtensionLibrary for GdView {}
