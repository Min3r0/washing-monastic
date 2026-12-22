//! Point d'entrée du jeu : crée l'application Bevy et branche nos plugins.

use bevy::prelude::*;
use washing_monastic::GamePlugin;
use washing_monastic::dungeon::FloorSeed;

fn main() -> AppExit {
    let mut app = App::new();
    // `cargo run -- 123456` rejoue l'étage de la graine 123456.
    if let Some(seed) = FloorSeed::from_args(std::env::args().skip(1)) {
        app.insert_resource(seed);
    }
    let window = WindowPlugin {
        primary_window: Some(Window {
            title: "Washing Monastic".into(),
            ..default()
        }),
        ..default()
    };
    app.add_plugins(
        DefaultPlugins
            .set(window)
            // Pixel art : chaque pixel reste net au lieu d'être flouté.
            .set(ImagePlugin::default_nearest()),
    )
    .add_plugins(GamePlugin)
    .run()
}
