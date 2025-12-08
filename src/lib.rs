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
    invalidated: bool,
    count: u32,
    label: Option<Gd<LabelComponent>>,
}

#[godot_api]
impl INode2D for ViewRoot {
    fn init(base: Base<Node2D>) -> Self {
        Self {
            base,
            invalidated: false,
            count: 0,
            label: None,
        }
    }

    fn ready(&mut self) {
        let mut gd = self.to_gd();

        let mut label = LabelComponent::new_alloc();
        label
            .bind_mut()
            .on_mouse_down(Box::new(move || gd.bind_mut().increment()));

        self.base_mut().add_child(&label);
        self.label = Some(label);
        self.update()
    }

    fn process(&mut self, _: f64) {
        if self.invalidated {
            self.update();
            self.invalidated = false;
        }
    }
}

impl ViewRoot {
    fn increment(&mut self) {
        self.count += 1;
        self.invalidated = true;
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
    mouse_down_handler: Option<Box<dyn FnMut()>>,
}

impl LabelComponent {
    pub fn update(&mut self, string: &str) {
        self.base_mut().set_text(string);
    }

    pub fn on_mouse_down(&mut self, handler: Box<dyn FnMut()>) -> &mut Self {
        self.mouse_down_handler = Some(handler);
        self
    }
}

#[godot_api]
impl ILabel for LabelComponent {
    fn init(base: Base<Label>) -> Self {
        Self {
            base,
            mouse_down_handler: None,
        }
    }

    fn ready(&mut self) {}

    fn input(&mut self, event: Gd<InputEvent>) {
        if let Ok(mouse_button_event) = event.try_cast::<InputEventMouseButton>() {
            if mouse_button_event.get_button_index() == MouseButton::LEFT
                && mouse_button_event.is_pressed()
            {
                if let Some(handler) = self.mouse_down_handler.as_deref_mut() {
                    handler();
                }
            }
        }
    }
}
