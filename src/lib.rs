//! Washing Monastic : roguelike temps réel.
//!
//! Chaque fonctionnalité vit dans son propre module et expose un plugin Bevy.
//! `GamePlugin` les assemble tous.

use bevy::prelude::*;

pub mod camera;
pub mod coins;
pub mod combat;
pub mod controls;
pub mod cursor;
pub mod dungeon;
pub mod enemies;
pub mod faith;
pub mod font;
pub mod minimap;
pub mod monastery;
pub mod obstacles;
pub mod penances;
pub mod player;
pub mod prayers;
pub mod ranks;
mod rng;
pub mod run;
pub mod save;
pub mod sprites;

/// Plugin racine : regroupe tous les plugins du jeu.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            camera::CameraPlugin,
            coins::CoinsPlugin,
            combat::CombatPlugin,
            controls::ControlsPlugin,
            cursor::CursorPlugin,
            dungeon::DungeonPlugin,
            enemies::EnemiesPlugin,
            faith::FaithPlugin,
            minimap::MinimapPlugin,
            monastery::MonasteryPlugin,
            player::PlayerPlugin,
            prayers::PrayersPlugin,
            run::RunPlugin,
            save::SavePlugin::default(),
            sprites::SpritesPlugin,
        ))
        // À part : Bevy n'accepte pas plus de 15 éléments à la suite.
        .add_plugins((font::FontPlugin, ranks::RanksPlugin));
    }
}
