//! Le moine joué : apparition et déplacement. Il porte un lanceur d'hosties.
//!
//! Il n'a pas encore de points de vie : les tirs ennemis s'arrêtent sur lui
//! sans le blesser, en attendant l'étape « vie, mort et recommencer ».

use bevy::prelude::*;

use crate::combat::{Hitbox, HostLauncher, Team};
use crate::controls::{ControlsSet, MovementIntent};

/// Fait apparaître le moine et le déplace selon les contrôles.
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player)
            .add_systems(Update, move_player.after(ControlsSet));
    }
}

/// Marqueur du moine joué par le joueur.
#[derive(Component)]
pub struct Player;

/// Vitesse maximale du moine, en pixels par seconde.
const PLAYER_SPEED: f32 = 300.0;
/// Rayon du cercle qui représente le moine (en attendant un vrai sprite).
const PLAYER_RADIUS: f32 = 20.0;
/// Couleur de bure brune du moine.
const PLAYER_COLOR: Color = Color::srgb(0.55, 0.38, 0.22);

fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        Player,
        HostLauncher::default(),
        Team::Monk,
        Hitbox {
            radius: PLAYER_RADIUS,
        },
        Mesh2d(meshes.add(Circle::new(PLAYER_RADIUS))),
        MeshMaterial2d(materials.add(PLAYER_COLOR)),
        Transform::default(),
    ));
}

fn move_player(
    intent: Res<MovementIntent>,
    time: Res<Time>,
    mut players: Query<&mut Transform, With<Player>>,
) {
    // Multiplier par le temps écoulé rend la vitesse indépendante des FPS.
    let step = intent.0 * PLAYER_SPEED * time.delta_secs();
    for mut transform in &mut players {
        transform.translation += step.extend(0.0);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;

    /// Durée simulée d'une image dans les tests (sous 250 ms, le maximum
    /// que Bevy accepte pour une image).
    const FRAME: Duration = Duration::from_millis(100);

    /// App minimale : le plugin du moine, sans fenêtre ni rendu,
    /// où chaque `app.update()` fait avancer le temps de [`FRAME`].
    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
            .init_asset::<Mesh>()
            .init_asset::<ColorMaterial>()
            .init_resource::<MovementIntent>()
            .add_plugins(PlayerPlugin);
        app
    }

    fn player_position(app: &mut App) -> Vec3 {
        let world = app.world_mut();
        let mut query = world.query_filtered::<&Transform, With<Player>>();
        let positions: Vec<Vec3> = query.iter(world).map(|t| t.translation).collect();
        assert_eq!(positions.len(), 1, "il doit y avoir exactement un moine");
        positions[0]
    }

    #[test]
    fn spawns_one_player_at_the_center() {
        let mut app = test_app();
        app.update();
        assert_eq!(player_position(&mut app), Vec3::ZERO);
    }

    #[test]
    fn moves_in_the_intended_direction_at_player_speed() {
        let mut app = test_app();
        app.update(); // 1re image : le moine apparaît, le temps démarre.
        app.update(); // 2e image : le temps avance de FRAME.
        let start = player_position(&mut app);

        app.insert_resource(MovementIntent(Vec2::X));
        app.update();

        let moved = player_position(&mut app) - start;
        let expected = PLAYER_SPEED * FRAME.as_secs_f32();
        assert!((moved.x - expected).abs() < 1e-3, "déplacé de {moved}");
        assert!(moved.y.abs() < 1e-6);
    }

    #[test]
    fn stays_still_without_intent() {
        let mut app = test_app();
        app.update();
        app.update();
        assert_eq!(player_position(&mut app), Vec3::ZERO);
    }
}
