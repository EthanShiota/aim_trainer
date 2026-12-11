#![allow(unused)]
use std::marker::PhantomData;

use bevy::{prelude::*, text::TextSection};

pub struct ResourceDisplayPlugin<R: Resource>(pub fn(&R) -> String);

fn update<R: Resource>(
    func: InMut<fn(&R) -> String>,
    mut q: Query<&mut Text, With<ResourceDisplay<R>>>,
    res: If<Res<R>>,
) {
    let text = func(&res.into_inner());
    for mut t in q.iter_mut() {
        *t.get_text_mut() = text.clone();
    }
}

impl<R: Resource> ResourceDisplayPlugin<R> {
    pub fn new(func: fn(&R) -> String) -> Self {
        Self(func)
    }
}
impl<R: Resource> Plugin for ResourceDisplayPlugin<R> {
    fn build(&self, app: &mut App) {
        let system = IntoSystem::into_system(update).with_input(self.0);
        app.add_systems(Update, system);
    }
}

#[derive(Component)]
pub struct ResourceDisplay<R: Resource>(PhantomData<R>);
impl<R: Resource> Clone for ResourceDisplay<R> {
    fn clone(&self) -> Self {
        Self::new()
    }
}

impl<R: Resource> Default for ResourceDisplay<R> {
    fn default() -> Self {
        Self::new()
    }
}
impl<R: Resource> Copy for ResourceDisplay<R> {}

impl<R: Resource> ResourceDisplay<R> {
    pub fn new() -> Self {
        Self(PhantomData)
    }
}
