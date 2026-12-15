//! Point d'entrée du jeu : crée l'application Bevy et branche nos plugins.

use bevy::prelude::*;
use washing_monastic::GamePlugin;

fn main() -> AppExit {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Washing Monastic".into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(GamePlugin)
        .run()
}
