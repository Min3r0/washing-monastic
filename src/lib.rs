//! Washing Monastic : roguelike temps réel.
//!
//! Chaque fonctionnalité vit dans son propre module et expose un plugin Bevy.
//! `GamePlugin` les assemble tous.

use bevy::prelude::*;

pub mod camera;
pub mod controls;
pub mod player;

/// Plugin racine : regroupe tous les plugins du jeu.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            camera::CameraPlugin,
            controls::ControlsPlugin,
            player::PlayerPlugin,
        ));
    }
}
