//! Caméra 2D principale.

use bevy::prelude::*;

/// Ajoute la caméra du jeu au démarrage.
pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_main_camera);
    }
}

/// Marqueur pour retrouver la caméra principale dans les requêtes.
#[derive(Component)]
pub struct MainCamera;

fn spawn_main_camera(mut commands: Commands) {
    commands.spawn((Camera2d, MainCamera));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawns_exactly_one_main_camera() {
        let mut app = App::new();
        app.add_plugins(CameraPlugin);

        app.update();

        let world = app.world_mut();
        let count = world.query::<&MainCamera>().iter(world).count();
        assert_eq!(count, 1);
    }
}
