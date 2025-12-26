pub mod bot;
pub mod chips;
pub mod constants;
pub mod human;
pub mod player;

use bevy::prelude::*;

pub struct TenPercentPlugin;
impl Plugin for TenPercentPlugin {
    fn build(&self, app: &mut App) {}
}
