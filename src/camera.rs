//! Caméra 2D principale : elle suit le moine en douceur.

use bevy::prelude::*;
use bevy::transform::TransformSystems;

use crate::player::Player;

/// Ajoute la caméra du jeu au démarrage et la fait suivre le moine.
pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_main_camera).add_systems(
            PostUpdate,
            follow_player
                .in_set(CameraSet)
                .before(TransformSystems::Propagate),
        );
    }
}

/// Marqueur pour retrouver la caméra principale dans les requêtes.
#[derive(Component)]
pub struct MainCamera;

/// Groupe du système qui déplace la caméra. Ce qui corrige la position du
/// moine (les murs) se place `.before(CameraSet)` pour que la caméra vise
/// sa position finale.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct CameraSet;

/// Vitesse à laquelle la caméra rattrape le moine : plus c'est grand, plus
/// elle colle. À 8, elle a fait 99,9 % du chemin en un peu moins d'une seconde.
const FOLLOW_SHARPNESS: f32 = 8.0;

fn spawn_main_camera(mut commands: Commands) {
    commands.spawn((Camera2d, MainCamera));
}

fn follow_player(
    time: Res<Time>,
    players: Query<(&Transform, Ref<Player>), Without<MainCamera>>,
    mut cameras: Query<&mut Transform, With<MainCamera>>,
) {
    let Ok((transform, player)) = players.single() else {
        return;
    };
    let target = transform.translation.truncate();
    let blend = if player.is_added() {
        // Il vient d'arriver quelque part : la caméra y est déjà.
        1.0
    } else {
        // Rattrapage exponentiel : le même rendu quel que soit le nombre d'images par seconde.
        1.0 - (-FOLLOW_SHARPNESS * time.delta_secs()).exp()
    };
    for mut camera in &mut cameras {
        let position = camera.translation.truncate().lerp(target, blend);
        camera.translation = position.extend(camera.translation.z);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .add_plugins(CameraPlugin);
        app
    }

    fn camera_position(app: &mut App) -> Vec2 {
        let world = app.world_mut();
        let mut query = world.query_filtered::<&Transform, With<MainCamera>>();
        query
            .iter(world)
            .next()
            .map_or(Vec2::NAN, |t| t.translation.truncate())
    }

    #[test]
    fn spawns_exactly_one_main_camera() {
        let mut app = test_app();

        app.update();

        let world = app.world_mut();
        let count = world.query::<&MainCamera>().iter(world).count();
        assert_eq!(count, 1);
    }

    #[test]
    fn camera_is_already_there_when_the_monk_arrives() {
        let mut app = test_app();
        app.update();
        let monk = Vec2::new(500.0, -200.0);
        app.world_mut()
            .spawn((Player, Transform::from_translation(monk.extend(0.0))));

        app.update();

        assert!(camera_position(&mut app).distance(monk) < 1e-3);
    }

    #[test]
    fn camera_moves_towards_the_monk() {
        let mut app = test_app();
        let monk = Vec2::new(500.0, -200.0);
        let player = app.world_mut().spawn((Player, Transform::default())).id();
        app.update();
        app.world_mut()
            .entity_mut(player)
            .insert(Transform::from_translation(monk.extend(0.0)));
        app.update();
        let start = camera_position(&mut app);

        for _ in 0..30 {
            app.update();
        }

        let end = camera_position(&mut app);
        assert!(end.distance(monk) < start.distance(monk));
        assert!(end.distance(monk) < 1.0, "caméra en {end}");
    }
}
