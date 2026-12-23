//! Tests de la férule : l'onde en ligne et l'onde en cercle.

use std::time::Duration;

use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::combat::{CombatPlugin, MAX_LEVEL, WeaponSwing, upgraded};
use crate::controls::{AimIntent, FireIntent};
use crate::obstacles::Obstacle;
use crate::sprites::init_sprite_assets;

/// Durée simulée d'une image.
const FRAME: Duration = Duration::from_millis(20);
const ENEMY_HEALTH: f32 = 100.0;

/// Le combat, avec un moine en (0, 0) armé de la férule, qui vise à droite.
fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    init_sprite_assets(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(FireIntent(false))
        .insert_resource(AimIntent::Direction(Vec2::X))
        .insert_resource(EquippedWeapon::Ferula)
        .add_plugins(CombatPlugin);
    app.world_mut()
        .spawn((WeaponSwing::default(), Team::Monk, Transform::default()));
    app.update(); // Image de démarrage : le temps n'avance pas encore.
    app
}

fn play(app: &mut App, seconds: f32) {
    let mut elapsed = 0.0;
    while elapsed < seconds {
        app.update();
        elapsed += FRAME.as_secs_f32();
    }
}

/// Tient le bouton `seconds` secondes, puis laisse le coup finir.
fn strike(app: &mut App, seconds: f32) {
    app.insert_resource(FireIntent(true));
    play(app, seconds);
    app.insert_resource(FireIntent(false));
    play(app, 1.8);
}

fn quick_blow(app: &mut App) {
    strike(app, 0.05);
}

fn charged_blow(app: &mut App) {
    strike(app, 1.1);
}

fn spawn_enemy(app: &mut App, position: Vec2) -> Entity {
    app.world_mut()
        .spawn((
            Hitbox { radius: 18.0 },
            Team::Enemies,
            Health::new(ENEMY_HEALTH),
            Knockback::default(),
            Transform::from_translation(position.extend(0.0)),
        ))
        .id()
}

fn health_lost(app: &App, entity: Entity) -> f32 {
    app.world()
        .get::<Health>(entity)
        .map_or(f32::NAN, |health| health.max() - health.current())
}

fn position_of(app: &App, entity: Entity) -> Vec2 {
    app.world()
        .get::<Transform>(entity)
        .map_or(Vec2::NAN, |transform| transform.translation.truncate())
}

#[test]
fn the_wave_goes_through_everyone_in_line_once() {
    let mut app = test_app();
    let in_line = [30.0, 120.0, 280.0].map(|x| spawn_enemy(&mut app, Vec2::new(x, 0.0)));
    let spared = [
        Vec2::new(150.0, 90.0),
        Vec2::new(-80.0, 0.0),
        Vec2::new(500.0, 0.0),
    ]
    .map(|position| spawn_enemy(&mut app, position));

    quick_blow(&mut app);

    for enemy in in_line {
        assert!((health_lost(&app, enemy) - FERULA_DAMAGE[0]).abs() < 1e-4);
    }
    for enemy in spared {
        assert!(health_lost(&app, enemy).abs() < 1e-6);
    }
}

#[test]
fn the_charged_blow_hurts_and_pushes_all_around() {
    let mut app = test_app();
    let places = [Vec2::X, Vec2::NEG_X, Vec2::Y].map(|direction| direction * 90.0);
    let enemies = places.map(|position| spawn_enemy(&mut app, position));

    charged_blow(&mut app);

    for (enemy, place) in enemies.into_iter().zip(places) {
        let expected = FERULA_DAMAGE[0] * CHARGED_FACTOR;
        assert!((health_lost(&app, enemy) - expected).abs() < 1e-4);
        let pushed = place + place.normalize() * PUSH_DISTANCE;
        assert!(position_of(&app, enemy).distance(pushed) < 1e-2);
    }
}

#[test]
fn a_column_protects_from_the_charged_blow() {
    let mut app = test_app();
    app.insert_resource(Obstacles(vec![Obstacle {
        solid: Rect::from_center_size(Vec2::new(50.0, 0.0), Vec2::splat(30.0)),
        is_tall: true,
    }]));
    let enemy = spawn_enemy(&mut app, Vec2::new(100.0, 0.0));

    charged_blow(&mut app);

    assert!(health_lost(&app, enemy).abs() < 1e-6);
}

#[test]
fn upgrades_hurt_more_and_reach_further() {
    let mut app = test_app();
    app.insert_resource(upgraded(Upgrade::FerulaMight, MAX_LEVEL));
    let enemy = spawn_enemy(&mut app, Vec2::new(100.0, 0.0));
    quick_blow(&mut app);
    assert!((health_lost(&app, enemy) - FERULA_DAMAGE[3]).abs() < 1e-4);

    for (level, is_reached) in [(0, false), (MAX_LEVEL, true)] {
        let mut app = test_app();
        app.insert_resource(upgraded(Upgrade::FerulaWave, level));
        let far = spawn_enemy(&mut app, Vec2::new(500.0, 0.0));
        quick_blow(&mut app);
        assert_eq!(health_lost(&app, far) > 0.0, is_reached);
    }
}
