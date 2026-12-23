//! Tests des cierges : la pose, les tirs et l'extinction.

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
const IN_RANGE: Vec2 = Vec2::new(200.0, 0.0);

/// Le combat, avec un moine en (0, 0) armé des cierges, qui vise à droite.
fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    init_sprite_assets(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(FireIntent(false))
        .insert_resource(AimIntent::Direction(Vec2::X))
        .insert_resource(EquippedWeapon::Candles)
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

/// Pose un seul cierge et attend que le moine se relève.
fn place_one(app: &mut App) {
    app.insert_resource(FireIntent(true));
    play(app, 0.05);
    app.insert_resource(FireIntent(false));
    play(app, 0.8);
}

fn spawn_enemy(app: &mut App, position: Vec2) -> Entity {
    app.world_mut()
        .spawn((
            Hitbox { radius: 18.0 },
            Team::Enemies,
            Health::new(ENEMY_HEALTH),
            Transform::from_translation(position.extend(0.0)),
        ))
        .id()
}

fn health_lost(app: &App, entity: Entity) -> f32 {
    app.world()
        .get::<Health>(entity)
        .map_or(f32::NAN, |health| health.max() - health.current())
}

fn candles(app: &mut App) -> Vec<Entity> {
    let world = app.world_mut();
    world
        .query_filtered::<Entity, With<Candle>>()
        .iter(world)
        .collect()
}

#[test]
fn a_candle_shoots_by_itself() {
    let mut app = test_app();
    let near = spawn_enemy(&mut app, IN_RANGE);
    let far = spawn_enemy(&mut app, Vec2::new(-600.0, 0.0));

    place_one(&mut app);
    play(&mut app, 3.0);

    let flames = health_lost(&app, near) / FLAME_DAMAGE;
    assert!((2.0..=4.0).contains(&flames), "{flames} flammes");
    assert!(health_lost(&app, far).abs() < 1e-6);
}

#[test]
fn one_candle_too_many_snuffs_the_oldest() {
    let mut app = test_app();
    place_one(&mut app);
    let oldest = candles(&mut app)[0];
    for _ in 1..MAX_CANDLES[0] {
        place_one(&mut app);
    }
    assert!(candles(&mut app).contains(&oldest));

    place_one(&mut app);

    let lit = candles(&mut app);
    assert_eq!(lit.len(), MAX_CANDLES[0]);
    assert!(!lit.contains(&oldest));
}

#[test]
fn a_candle_melts_in_the_end() {
    let mut app = test_app();
    place_one(&mut app);
    assert_eq!(candles(&mut app).len(), 1);

    play(&mut app, BURNING_SECONDS);

    assert_eq!(candles(&mut app), vec![]);
}

#[test]
fn changing_weapon_snuffs_them_all() {
    let mut app = test_app();
    place_one(&mut app);
    app.insert_resource(EquippedWeapon::Hosts);

    app.update();
    app.update();

    assert_eq!(candles(&mut app), vec![]);
}

#[test]
fn it_does_not_shoot_through_a_column() {
    let mut app = test_app();
    app.insert_resource(Obstacles(vec![Obstacle {
        solid: Rect::from_center_size(Vec2::new(120.0, 0.0), Vec2::splat(30.0)),
        is_tall: true,
    }]));
    let enemy = spawn_enemy(&mut app, IN_RANGE);

    place_one(&mut app);
    play(&mut app, 2.0);

    assert!(health_lost(&app, enemy).abs() < 1e-6);
}

#[test]
fn upgrades_light_more_candles_and_quicken_the_flames() {
    let mut app = test_app();
    app.insert_resource(upgraded(Upgrade::CandleCount, MAX_LEVEL));
    for _ in 0..8 {
        place_one(&mut app);
    }
    assert_eq!(candles(&mut app).len(), MAX_CANDLES[3]);

    let lost_at = |level| {
        let mut app = test_app();
        app.insert_resource(upgraded(Upgrade::CandleFlame, level));
        let enemy = spawn_enemy(&mut app, IN_RANGE);
        place_one(&mut app);
        play(&mut app, 3.0);
        health_lost(&app, enemy)
    };
    assert!(lost_at(MAX_LEVEL) > lost_at(0));
}
