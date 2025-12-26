use bevy::prelude::*;
use el10percent::TenPercentPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(TenPercentPlugin)
        .run();
}
