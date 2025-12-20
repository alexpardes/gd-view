use std::ops::{Deref, DerefMut};

pub struct ComponentState<T> {
    state: T,
    bindings: Vec<Box<dyn FnMut(&T)>>,
}

impl<T> ComponentState<T> {
    pub fn new(state: T) -> Self {
        Self {
            state,
            bindings: Vec::new(),
        }
    }

    pub fn state_mut(&mut self) -> StateRef<'_, T> {
        StateRef { component: self }
    }

    pub fn add_binding(&mut self, binding: Box<dyn FnMut(&T)>) {
        self.bindings.push(binding);
    }

    pub fn update(&mut self) {
        for binding in &mut self.bindings {
            binding(&self.state);
        }
    }
}

pub struct StateRef<'a, T> {
    component: &'a mut ComponentState<T>,
}

impl<'a, T> Deref for StateRef<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.component.state
    }
}

impl<'a, T> DerefMut for StateRef<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.component.state
    }
}

impl<'a, T> Drop for StateRef<'a, T> {
    fn drop(&mut self) {
        self.component.update();
    }
}
