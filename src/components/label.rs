use godot::{
    classes::{ILabel, InputEvent, InputEventMouseButton, Label},
    global::MouseButton,
    prelude::*,
};

#[derive(GodotClass)]
#[class(base=Label)]
pub struct LabelComponent {
    base: Base<Label>,
}

impl LabelComponent {
    pub fn update(&mut self, string: &str) {
        self.base_mut().set_text(string);
    }
}

#[godot_api]
impl LabelComponent {
    #[signal]
    pub fn clicked();
}

#[godot_api]
impl ILabel for LabelComponent {
    fn init(base: Base<Label>) -> Self {
        Self { base }
    }

    fn ready(&mut self) {}

    fn input(&mut self, event: Gd<InputEvent>) {
        if let Ok(mouse_button_event) = event.try_cast::<InputEventMouseButton>() {
            if mouse_button_event.get_button_index() == MouseButton::LEFT
                && mouse_button_event.is_pressed()
            {
                self.signals().clicked().emit();
            }
        }
    }
}
