use crate::{constants::STARTING_CHIPS, player::Player};
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, init_chip_component);
}

#[derive(Component, Deref, DerefMut)]
pub struct Chips(u32);

impl Chips {
    pub fn add(&mut self, chips: Chips) {
        **self += *chips;
    }

    pub fn remove(&mut self, chips: Chips) {
        **self -= *chips;
    }
}

pub fn init_chip_component(
    mut cmd: Commands,
    query: Query<Entity, (With<Player>, Without<Chips>)>,
) {
    for entt in query {
        cmd.entity(entt).insert_if_new(Chips(STARTING_CHIPS));
    }
}
