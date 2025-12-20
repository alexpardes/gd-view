use godot::prelude::*;

use crate::{
    component_state::{ComponentState, StateRef},
    components::label::LabelComponent,
};

#[derive(GodotClass)]
#[class(base=Node2D)]
pub struct ExampleComponent {
    base: Base<Node2D>,
    state: ComponentState<ExampleComponentState>,
}

struct ExampleComponentState {
    count: u32,
}

#[godot_api]
impl INode2D for ExampleComponent {
    fn init(base: Base<Node2D>) -> Self {
        Self {
            base,
            state: ComponentState::new(ExampleComponentState { count: 0 }),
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

        self.state.add_binding(Box::new(move |state| {
            label.bind_mut().update(&state.get_message())
        }));

        self.state.update()
    }
}

impl ExampleComponentState {
    fn get_message(&self) -> String {
        self.count.to_string()
    }
}

impl ExampleComponent {
    fn state_mut(&mut self) -> StateRef<'_, ExampleComponentState> {
        self.state.state_mut()
    }

    fn increment(&mut self) {
        self.state_mut().count += 1;
    }
}
