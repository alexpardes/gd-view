use std::ops::{Deref, DerefMut};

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
    state: ViewRootState,
    label: Option<Gd<LabelComponent>>,
}

struct ViewRootState {
    count: u32,
}

struct StateRef<'a> {
    component: &'a mut ViewRoot,
}

impl<'a> Deref for StateRef<'a> {
    type Target = ViewRootState;

    fn deref(&self) -> &Self::Target {
        &self.component.state
    }
}

impl<'a> DerefMut for StateRef<'a> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.component.state
    }
}

impl<'a> Drop for StateRef<'a> {
    fn drop(&mut self) {
        self.component.update();
    }
}

#[godot_api]
impl INode2D for ViewRoot {
    fn init(base: Base<Node2D>) -> Self {
        Self {
            base,
            state: ViewRootState { count: 0 },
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
    fn state(&self) -> &ViewRootState {
        &self.state
    }

    fn state_mut(&mut self) -> StateRef<'_> {
        StateRef { component: self }
    }

    fn increment(&mut self) {
        self.state_mut().count += 1;
    }

    fn update(&mut self) {
        let message = &self.get_message();
        self.label.as_mut().unwrap().bind_mut().update(message);
    }

    fn get_message(&self) -> String {
        self.state().count.to_string()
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
