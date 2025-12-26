use crate::bot::Bot;
use crate::constants::NUM_OF_BOTS;
use crate::human::Human;
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn_human_players);
    app.add_systems(Startup, spawn_bot_players);
}

#[derive(Component)]
pub struct Player;

fn spawn_human_players(mut cmd: Commands) {
    cmd.spawn((Human, Player));
}
fn spawn_bot_players(mut cmd: Commands) {
    for i in 0..NUM_OF_BOTS {
        cmd.spawn((Bot(i), Player));
    }
}
