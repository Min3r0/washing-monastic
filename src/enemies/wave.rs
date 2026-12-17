//! Vagues d'ennemis : en attendant les salles, un groupe d'ennemis apparaît
//! autour du centre, puis un nouveau peu après que le précédent est vaincu.
//!
//! Ce module sera remplacé par l'apparition des ennemis dans les salles.

use bevy::prelude::*;

use super::Enemy;
use super::charger::{ChargerAssets, spawn_charger};
use super::shooter::{ShooterAssets, spawn_shooter};

/// Fait apparaître une nouvelle vague quand il n'y a plus d'ennemis.
pub(super) struct WavePlugin;

impl Plugin for WavePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WaveCooldown>()
            .add_systems(Update, spawn_wave_when_cleared);
    }
}

/// Les types d'ennemis du MVP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EnemyKind {
    Charger,
    Shooter,
}

/// Composition d'une vague : type et position de chaque ennemi, en pixels.
/// Les positions sont près des bords d'une fenêtre de 1280 × 720.
const WAVE: [(EnemyKind, Vec2); 5] = [
    (EnemyKind::Charger, Vec2::new(-500.0, 250.0)),
    (EnemyKind::Charger, Vec2::new(500.0, -250.0)),
    (EnemyKind::Charger, Vec2::new(-500.0, -250.0)),
    (EnemyKind::Shooter, Vec2::new(500.0, 250.0)),
    (EnemyKind::Shooter, Vec2::new(0.0, 300.0)),
];

/// Pause entre la fin d'une vague et l'arrivée de la suivante, en secondes.
const WAVE_DELAY: f32 = 2.0;

/// Temps restant avant la prochaine vague, une fois la salle vidée.
/// À zéro au lancement : la première vague arrive tout de suite.
#[derive(Resource, Debug, Default)]
struct WaveCooldown(f32);

fn spawn_wave_when_cleared(
    mut commands: Commands,
    time: Res<Time>,
    mut cooldown: ResMut<WaveCooldown>,
    charger_assets: Option<Res<ChargerAssets>>,
    shooter_assets: Option<Res<ShooterAssets>>,
    enemies: Query<(), With<Enemy>>,
) {
    if !enemies.is_empty() {
        return;
    }
    cooldown.0 -= time.delta_secs();
    if cooldown.0 > 0.0 {
        return;
    }
    let (Some(charger_assets), Some(shooter_assets)) = (charger_assets, shooter_assets) else {
        return;
    };
    for (kind, position) in WAVE {
        match kind {
            EnemyKind::Charger => spawn_charger(&mut commands, &charger_assets, position),
            EnemyKind::Shooter => spawn_shooter(&mut commands, &shooter_assets, position),
        }
    }
    cooldown.0 = WAVE_DELAY;
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::TimeUpdateStrategy;

    use super::*;
    use crate::enemies::EnemiesPlugin;

    const FRAME: Duration = Duration::from_millis(100);

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
            .init_asset::<Mesh>()
            .init_asset::<ColorMaterial>()
            .add_plugins(EnemiesPlugin);
        app
    }

    fn enemy_count(app: &mut App) -> usize {
        let world = app.world_mut();
        world
            .query_filtered::<(), With<Enemy>>()
            .iter(world)
            .count()
    }

    fn despawn_all_enemies(app: &mut App) {
        let world = app.world_mut();
        let enemies: Vec<Entity> = world
            .query_filtered::<Entity, With<Enemy>>()
            .iter(world)
            .collect();
        for enemy in enemies {
            world.despawn(enemy);
        }
    }

    #[test]
    fn first_wave_arrives_at_start() {
        let mut app = test_app();
        app.update();
        app.update();
        assert_eq!(enemy_count(&mut app), WAVE.len());
    }

    #[test]
    fn next_wave_arrives_after_a_pause() {
        let mut app = test_app();
        app.update();
        app.update();
        despawn_all_enemies(&mut app);

        app.update();
        assert_eq!(enemy_count(&mut app), 0, "pause avant la vague suivante");

        let mut elapsed = Duration::ZERO;
        while elapsed.as_secs_f32() <= WAVE_DELAY {
            app.update();
            elapsed += FRAME;
        }
        assert_eq!(enemy_count(&mut app), WAVE.len());
    }
}
