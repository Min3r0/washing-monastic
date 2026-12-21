//! Washing Monastic : roguelike temps réel.
//!
//! Chaque fonctionnalité vit dans son propre module et expose un plugin Bevy.
//! `GamePlugin` les assemble tous.

use bevy::prelude::*;

pub mod camera;
pub mod combat;
pub mod controls;
pub mod dungeon;
pub mod enemies;
pub mod minimap;
pub mod player;
pub mod run;

/// Plugin racine : regroupe tous les plugins du jeu.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            camera::CameraPlugin,
            combat::CombatPlugin,
            controls::ControlsPlugin,
            dungeon::DungeonPlugin,
            enemies::EnemiesPlugin,
            minimap::MinimapPlugin,
            player::PlayerPlugin,
            run::RunPlugin,
        ));
    }
}
