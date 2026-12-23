//! Tests des deniers dans le jeu (sans fenêtre) : tomber, être ramassés,
//! survivre à la fin de la run.

use std::time::Duration;

use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::combat::{CombatPlugin, Health};
use crate::controls::{AimIntent, ConfirmIntent, FireIntent, MovementIntent};
use crate::dungeon::WalkableArea;
use crate::player::PlayerPlugin;
use crate::run::{RunPlugin, RunState, start_in_run};
use crate::sprites::{DepthSorted, init_sprite_assets};

const REWARD: u32 = 12;
const FAR: Vec2 = Vec2::new(500.0, 0.0);
const NEAR: Vec2 = Vec2::new(60.0, 0.0);
/// Assez d'images pour que les pièces tombent et rejoignent le moine.
const A_WHILE: u32 = 40;

fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), StatesPlugin));
    init_sprite_assets(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        50,
    )))
    .init_resource::<MovementIntent>()
    .init_resource::<AimIntent>()
    .init_resource::<FireIntent>()
    .init_resource::<ConfirmIntent>()
    .insert_resource(WalkableArea::hall(Rect::from_center_size(
        Vec2::ZERO,
        Vec2::splat(2000.0),
    )))
    .add_plugins((RunPlugin, CombatPlugin, PlayerPlugin, CoinsPlugin));
    start_in_run(&mut app);
    app.update();
    app
}

fn spawn_enemy(app: &mut App, position: Vec2, damage: f32) {
    let mut health = Health::new(1.0);
    health.take_damage(damage);
    app.world_mut().spawn((
        health,
        CoinReward(REWARD),
        DepthSorted { body_height: 40.0 },
        Transform::from_translation(position.extend(0.0)),
    ));
}

fn wait(app: &mut App, frames: u32) {
    for _ in 0..frames {
        app.update();
    }
}

fn coins(app: &App) -> u32 {
    app.world().resource::<Purse>().coins()
}

fn coins_on_the_ground(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&Coin>().iter(world).count()
}

fn end_run(app: &mut App, state: RunState) {
    app.world_mut()
        .resource_mut::<NextState<RunState>>()
        .set(state);
    app.update();
}

#[test]
fn far_coins_wait_on_the_ground() {
    let mut app = test_app();
    spawn_enemy(&mut app, FAR, 1.0);

    wait(&mut app, A_WHILE);

    assert_eq!(coins(&app), 0);
    assert_eq!(coins_on_the_ground(&mut app), 3, "un tas et deux pièces");
}

#[test]
fn the_monk_picks_up_the_coins_he_walks_by() {
    let mut app = test_app();
    spawn_enemy(&mut app, NEAR, 1.0);

    wait(&mut app, A_WHILE);

    assert_eq!(coins(&app), REWARD);
    assert_eq!(coins_on_the_ground(&mut app), 0);
}

#[test]
fn a_living_enemy_drops_nothing() {
    let mut app = test_app();
    spawn_enemy(&mut app, FAR, 0.0);

    wait(&mut app, A_WHILE);

    assert_eq!(coins_on_the_ground(&mut app), 0);
}

#[test]
fn coins_never_fall_in_a_wall() {
    let mut app = test_app();
    let floor = Rect::from_center_size(Vec2::ZERO, Vec2::splat(2000.0));
    spawn_enemy(&mut app, floor.min, 1.0);

    wait(&mut app, A_WHILE);

    let world = app.world_mut();
    for transform in world.query_filtered::<&Transform, With<Coin>>().iter(world) {
        assert!(floor.contains(transform.translation.truncate()));
    }
}

#[test]
fn a_victorious_monk_takes_the_remaining_coins_home() {
    let mut app = test_app();
    spawn_enemy(&mut app, FAR, 1.0);
    wait(&mut app, 2);

    end_run(&mut app, RunState::Monastery);

    assert_eq!(coins(&app), REWARD);
    assert_eq!(coins_on_the_ground(&mut app), 0);
}

#[test]
fn a_fallen_monk_keeps_his_purse_but_loses_what_is_on_the_ground() {
    let mut app = test_app();
    spawn_enemy(&mut app, NEAR, 1.0);
    wait(&mut app, A_WHILE);
    spawn_enemy(&mut app, FAR, 1.0);
    wait(&mut app, 2);

    end_run(&mut app, RunState::GameOver);
    end_run(&mut app, RunState::Monastery);

    assert_eq!(coins(&app), REWARD);
    assert_eq!(coins_on_the_ground(&mut app), 0);
}

#[test]
fn the_label_shows_the_purse() {
    let mut app = test_app();
    app.world_mut().resource_mut::<Purse>().gain(37);

    app.update();

    let world = app.world_mut();
    let labels: Vec<&str> = world
        .query_filtered::<&Text, With<PurseLabel>>()
        .iter(world)
        .map(|text| text.0.as_str())
        .collect();
    assert_eq!(labels, vec!["37"]);
}

#[test]
fn the_purse_only_pays_what_it_can() {
    let mut purse = Purse::new(20);
    assert!(purse.spend(15));
    assert!(!purse.spend(15));
    assert_eq!(purse.coins(), 5);
}
