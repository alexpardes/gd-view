use godot::prelude::*;

mod component_state;
mod components;

struct GdView;

#[gdextension]
unsafe impl ExtensionLibrary for GdView {}
