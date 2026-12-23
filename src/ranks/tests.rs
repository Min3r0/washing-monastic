//! Tests des grades et des stats dans le jeu (sans fenêtre).

use bevy::state::app::StatesPlugin;

use super::*;
use crate::combat::{CombatPlugin, CriticalLabel, Hitbox};
use crate::controls::{AimIntent, ConfirmIntent, FireIntent};
use crate::obstacles::Obstacles;
use crate::run::{RunPlugin, start_in_run};
use crate::sprites::init_sprite_assets;

const ENEMY_HEALTH: f32 = 100.0;

fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), StatesPlugin));
    init_sprite_assets(&mut app);
    app.init_resource::<AimIntent>()
        .init_resource::<FireIntent>()
        .init_resource::<ConfirmIntent>()
        .init_resource::<Obstacles>()
        .add_plugins((RunPlugin, CombatPlugin, RanksPlugin));
    start_in_run(&mut app);
    app.update();
    app
}

fn career(app: &App) -> Career {
    *app.world().resource::<Career>()
}

fn go_to(app: &mut App, state: RunState) {
    app.world_mut()
        .resource_mut::<NextState<RunState>>()
        .set(state);
    app.update();
}

fn count<C: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query_filtered::<(), With<C>>().iter(world).count()
}

fn spawn_enemy(app: &mut App) -> Entity {
    app.world_mut()
        .spawn((
            Enemy,
            Hitbox { radius: 18.0 },
            Health::new(ENEMY_HEALTH),
            Transform::default(),
        ))
        .id()
}

fn hurt(app: &mut App, enemy: Entity, damage: f32) {
    if let Some(mut health) = app.world_mut().get_mut::<Health>(enemy) {
        health.take_damage(damage);
    }
}

/// Un moine très gradé, qui a mis tous les points possibles dans `stat`.
fn master(app: &mut App, stat: Stat) {
    let mut career = Career::default();
    for _ in 0..100 {
        career.finish_run();
    }
    let mut stats = MonkStats::default();
    while stats.raise(stat, career) {}
    app.insert_resource(career).insert_resource(stats);
}

#[test]
fn each_monster_counts_once() {
    let mut app = test_app();
    let enemy = spawn_enemy(&mut app);
    app.update();
    assert_eq!(career(&app).monsters(), 0);

    hurt(&mut app, enemy, ENEMY_HEALTH);
    app.update();
    app.update();

    assert_eq!(career(&app).monsters(), 1);
}

#[test]
fn a_run_counts_when_it_ends_won_or_lost() {
    let mut app = test_app();
    assert_eq!(career(&app).runs(), 0);
    go_to(&mut app, RunState::GameOver);
    assert_eq!(career(&app).runs(), 1);
    go_to(&mut app, RunState::Monastery);
    go_to(&mut app, RunState::Playing);
    assert_eq!(career(&app).runs(), 1);
    go_to(&mut app, RunState::Monastery);
    assert_eq!(career(&app).runs(), 2);
}

#[test]
fn a_promotion_is_announced_once() {
    let mut app = test_app();
    go_to(&mut app, RunState::Monastery);
    assert_eq!(count::<PromotionBanner>(&mut app), 0, "toujours novice");
    assert_eq!(count::<RankPanel>(&mut app), 1);

    go_to(&mut app, RunState::Playing);
    master(&mut app, Stat::Might);
    go_to(&mut app, RunState::Monastery);
    assert_eq!(count::<PromotionBanner>(&mut app), 1);

    go_to(&mut app, RunState::Playing);
    go_to(&mut app, RunState::Monastery);
    assert_eq!(count::<PromotionBanner>(&mut app), 0);
}

#[test]
fn might_makes_every_blow_stronger() {
    let mut app = test_app();
    master(&mut app, Stat::Might);
    let enemy = spawn_enemy(&mut app);
    app.update();

    hurt(&mut app, enemy, 10.0);

    let lost = app
        .world()
        .get::<Health>(enemy)
        .map(|health| ENEMY_HEALTH - health.current());
    assert!(
        lost.is_some_and(|lost| (lost - 15.0).abs() < 1e-3),
        "{lost:?}"
    );
}

#[test]
fn tempo_speeds_the_weapons_up() {
    let mut app = test_app();
    master(&mut app, Stat::Tempo);
    app.update();
    let speed = app.world().resource::<AttackSpeed>().0;
    assert!((speed - 1.4).abs() < 1e-3, "{speed}");
}

#[test]
fn critical_hits_are_shown() {
    let mut app = test_app();
    let enemy = spawn_enemy(&mut app);
    if let Some(mut health) = app.world_mut().get_mut::<Health>(enemy) {
        health.face_blows(1.0, true);
        health.take_damage(1.0);
    }
    app.update();
    app.update();
    assert_eq!(count::<CriticalLabel>(&mut app), 1);
}
