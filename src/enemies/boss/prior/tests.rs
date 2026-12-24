use std::time::Duration;

use bevy::ecs::system::RunSystemOnce;
use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::combat::Projectile;
use crate::enemies::EnemiesPlugin;
use crate::enemies::boss::BossHealthBar;
use crate::enemies::charger::Charger;
use crate::sprites::init_sprite_assets;

#[test]
fn drifts_towards_the_monk() {
    let step = drift_step(Vec2::ZERO, Vec2::new(500.0, 0.0), 5.0);
    assert_eq!(step, Vec2::new(5.0, 0.0));
}

#[test]
fn keeps_some_distance_while_drifting() {
    let step = drift_step(Vec2::new(DRIFT_STOP_DISTANCE, 0.0), Vec2::ZERO, 5.0);
    assert_eq!(step, Vec2::ZERO);
}

/// App avec un moine en (0, 0) et un boss à droite, le temps avançant de
/// 0,1 s à chaque image.
fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    init_sprite_assets(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        100,
    )))
    .add_plugins(EnemiesPlugin);
    app.update();
    app.world_mut().spawn((Player, Transform::default()));
    app.world_mut()
        .run_system_once(spawn_test_boss)
        .expect("l'apparence du boss est prête après la première image");
    app
}

fn spawn_test_boss(mut commands: Commands, assets: Res<PriorAssets>) {
    spawn_prior(&mut commands, &assets, Vec2::new(400.0, 0.0));
}

fn count<T: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&T>().iter(world).count()
}

fn hurt_boss(app: &mut App, amount: f32) {
    let world = app.world_mut();
    for mut health in world
        .query_filtered::<&mut Health, With<Boss>>()
        .iter_mut(world)
    {
        health.take_damage(amount);
    }
}

#[test]
fn fires_curses_after_a_short_delay() {
    let mut app = test_app();
    // Il sort de terre, marque une courte pause, puis attaque.
    for _ in 0..25 {
        app.update();
    }
    assert!(count::<Projectile>(&mut app) > 0);
}

#[test]
fn shows_a_health_bar_while_alive() {
    let mut app = test_app();
    app.update();
    assert_eq!(count::<BossHealthBar>(&mut app), 1);

    let world = app.world_mut();
    let bosses: Vec<Entity> = world
        .query_filtered::<Entity, With<Boss>>()
        .iter(world)
        .collect();
    for boss in bosses {
        world.despawn(boss);
    }
    app.update();
    assert_eq!(count::<BossHealthBar>(&mut app), 0);
}

#[test]
fn enrages_and_calls_for_help_at_half_health() {
    let mut app = test_app();
    app.update();
    hurt_boss(&mut app, BOSS_HEALTH * 0.4);
    app.update();
    assert_eq!(count::<Charger>(&mut app), 0);

    hurt_boss(&mut app, BOSS_HEALTH * 0.2);
    app.update();
    assert_eq!(count::<Charger>(&mut app), 2);

    // Une seule fois, même s'il continue de perdre de la vie.
    hurt_boss(&mut app, 1.0);
    app.update();
    assert_eq!(count::<Charger>(&mut app), 2);
}
