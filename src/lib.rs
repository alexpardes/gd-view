use std::{cell::RefCell, rc::Rc};

use godot::{
    classes::{ILabel, InputEvent, InputEventMouseButton, Label},
    global::MouseButton,
    prelude::*,
};

struct GdView;

#[gdextension]
unsafe impl ExtensionLibrary for GdView {}

pub struct ClickEvent {}

struct PendingEvent<T> {
    pub event: T,
    pub handler: Rc<RefCell<dyn FnMut(&T)>>,
}

impl<T> PendingEvent<T> {
    pub fn new(event: T, handler: Rc<RefCell<dyn FnMut(&T)>>) -> Self {
        Self { event, handler }
    }
}

trait ResolveableEvent {
    fn resolve(&self);
}

impl<T> ResolveableEvent for PendingEvent<T> {
    fn resolve(&self) {
        self.handler.borrow_mut()(&self.event)
    }
}

thread_local! {
    static PENDING_EVENTS: RefCell<Vec<Box<dyn ResolveableEvent>>> = RefCell::new(Vec::new());
}

fn queue_event<T: 'static>(event: T, handler: Rc<RefCell<dyn FnMut(&T)>>) {
    PENDING_EVENTS.with(|events| {
        events
            .borrow_mut()
            .push(Box::new(PendingEvent::new(event, handler)))
    });
}

#[derive(GodotClass)]
#[class(base=Node2D)]
pub struct ViewRoot {
    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for ViewRoot {
    fn init(base: Base<Node2D>) -> Self {
        Self { base }
    }

    fn ready(&mut self) {
        self.base_mut().add_child(&MyComponent::new_alloc());
    }

    fn process(&mut self, _delta: f32) {
        PENDING_EVENTS.with(|events| {
            for event in events.take() {
                event.resolve();
            }
        })
    }
}

#[derive(GodotClass)]
#[class(base=Node2D)]
struct MyComponent {
    base: Base<Node2D>,
    count: u32,
    label: Option<Gd<LabelComponent>>,
}

#[godot_api]
impl INode2D for MyComponent {
    fn init(base: Base<Node2D>) -> Self {
        Self {
            base,
            count: 0,
            label: None,
        }
    }

    fn ready(&mut self) {
        let mut gd = self.to_gd();

        let mut label = LabelComponent::new_alloc();
        label
            .bind_mut()
            .on_mouse_down(Box::new(move |_| gd.bind_mut().increment()));

        self.base_mut().add_child(&label);
        self.label = Some(label);
        self.update()
    }
}

impl MyComponent {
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
    mouse_down_handler: Option<Rc<RefCell<dyn FnMut(&ClickEvent)>>>,
}

impl LabelComponent {
    pub fn update(&mut self, string: &str) {
        self.base_mut().set_text(string);
    }

    pub fn on_mouse_down(&mut self, handler: Box<dyn FnMut(&ClickEvent)>) -> &mut Self {
        self.mouse_down_handler = Some(Rc::new(RefCell::new(handler)));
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

    fn gui_input(&mut self, event: Gd<InputEvent>) {
        if let Ok(mouse_button_event) = event.try_cast::<InputEventMouseButton>() {
            if mouse_button_event.get_button_index() == MouseButton::LEFT
                && mouse_button_event.is_pressed()
            {
                if let Some(handler) = self.mouse_down_handler.clone() {
                    queue_event(ClickEvent {}, handler);
                }
            }
        }
    }
}
