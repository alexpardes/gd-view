use godot::{classes::Label, prelude::*};

struct GdView;

#[gdextension]
unsafe impl ExtensionLibrary for GdView {}

#[derive(GodotClass)]
#[class(base=Node2D)]
struct ViewRoot {
    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for ViewRoot {
    fn init(base: Base<Node2D>) -> Self {
        Self { base }
    }

    fn ready(&mut self) {
        let mut label = Label::new_alloc();
        label.set_text("Hello world!");
        self.base_mut().add_child(&label);
    }
}
