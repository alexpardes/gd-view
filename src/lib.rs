use godot::{
    classes::{ILabel, InputEvent, InputEventMouseButton, Label},
    global::MouseButton,
    prelude::*,
};

struct GdView;

#[gdextension]
unsafe impl ExtensionLibrary for GdView {}

#[derive(GodotClass)]
#[class(base=Node2D)]
struct ViewRoot {
    base: Base<Node2D>,
    count: u32,
    label: Option<Gd<LabelComponent>>,
}

#[godot_api]
impl INode2D for ViewRoot {
    fn init(base: Base<Node2D>) -> Self {
        Self {
            base,
            count: 0,
            label: None,
        }
    }

    fn ready(&mut self) {
        let mut label = LabelComponent::new_alloc();
        label
            .bind_mut()
            .signals()
            .clicked()
            .connect_other(self, Self::increment);

        self.base_mut().add_child(&label);
        self.label = Some(label);
        self.update()
    }
}

impl ViewRoot {
    fn increment(&mut self) {
        self.count += 1;
        self.update();
    }

    fn update(&mut self) {
        let message = &self.get_message();
        self.label.as_mut().unwrap().bind_mut().update(message);
    }

    fn get_message(&self) -> String {
        self.count.to_string()
    }
}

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
    fn clicked();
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
