//! Tests de la patène : le lancer, les coups à chaque trajet et le retour.

use std::time::Duration;

use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::combat::{CombatPlugin, KeepWhenDead, upgraded};
use crate::sprites::{OneShotEffect, init_sprite_assets};

/// Durée simulée d'une image.
const FRAME: Duration = Duration::from_millis(20);
const ENEMY_HEALTH: f32 = 100.0;
/// Durée maximale de l'aller, sans amélioration.
const OUTBOUND_SECONDS: f32 = 1.5;

/// Le combat, avec un moine en (0, 0) armé de la patène, qui vise à droite.
/// Il n'y a pas de murs : ils sont testés avec le donjon.
fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    init_sprite_assets(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(FireIntent(false))
        .insert_resource(AimIntent::Direction(Vec2::X))
        .insert_resource(EquippedWeapon::Paten)
        .add_plugins(CombatPlugin);
    app.world_mut()
        .spawn((PatenThrower::default(), Team::Monk, Transform::default()));
    app.update(); // Image de démarrage : le temps n'avance pas encore.
    app
}

/// Lance une patène et relâche aussitôt le bouton.
fn throw_once(app: &mut App) {
    app.insert_resource(FireIntent(true));
    app.update();
    app.insert_resource(FireIntent(false));
    while !is_flying(app) {
        app.update();
    }
}

fn play(app: &mut App, seconds: f32) {
    let mut elapsed = 0.0;
    while elapsed < seconds {
        app.update();
        elapsed += FRAME.as_secs_f32();
    }
}

fn spawn_target(app: &mut App, team: Team, position: Vec2) -> Entity {
    app.world_mut()
        .spawn((
            Hitbox { radius: 18.0 },
            team,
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

fn patens(app: &mut App) -> Vec<Entity> {
    let world = app.world_mut();
    world
        .query_filtered::<Entity, With<Paten>>()
        .iter(world)
        .collect()
}

fn is_flying(app: &mut App) -> bool {
    !patens(app).is_empty()
}

fn monk(app: &mut App) -> Entity {
    let world = app.world_mut();
    let monks: Vec<Entity> = world
        .query_filtered::<Entity, With<PatenThrower>>()
        .iter(world)
        .collect();
    monks[0]
}

fn is_empty_handed(app: &mut App) -> bool {
    let monk = monk(app);
    app.world()
        .get::<PatenThrower>(monk)
        .is_some_and(PatenThrower::is_empty_handed)
}

#[test]
fn it_hits_everyone_on_its_way_out_and_back() {
    let mut app = test_app();
    let near = spawn_target(&mut app, Team::Enemies, Vec2::new(150.0, 0.0));
    let far = spawn_target(&mut app, Team::Enemies, Vec2::new(400.0, 0.0));
    let aside = spawn_target(&mut app, Team::Enemies, Vec2::new(150.0, 100.0));
    let ally = spawn_target(&mut app, Team::Monk, Vec2::new(150.0, 0.0));

    throw_once(&mut app);
    play(&mut app, OUTBOUND_SECONDS * 0.8);
    for enemy in [near, far] {
        assert!((health_lost(&app, enemy) - PATEN_DAMAGE[0]).abs() < 1e-6);
    }

    play(&mut app, OUTBOUND_SECONDS * 1.5);
    for enemy in [near, far] {
        assert!((health_lost(&app, enemy) - 2.0 * PATEN_DAMAGE[0]).abs() < 1e-6);
    }
    assert!(health_lost(&app, aside).abs() < 1e-6);
    assert!(health_lost(&app, ally).abs() < 1e-6);
    assert!(!is_flying(&mut app), "il l'a rattrapée");
    assert!(!is_empty_handed(&mut app));
}

#[test]
fn a_sharper_paten_hurts_more() {
    let mut app = test_app();
    app.insert_resource(upgraded(Upgrade::PatenEdge, 1));
    let enemy = spawn_target(&mut app, Team::Enemies, Vec2::new(150.0, 0.0));
    throw_once(&mut app);
    play(&mut app, OUTBOUND_SECONDS * 0.8);
    assert!((health_lost(&app, enemy) - PATEN_DAMAGE[1]).abs() < 1e-6);
}

#[test]
fn it_follows_a_monk_who_moved() {
    let mut app = test_app();
    throw_once(&mut app);
    let monk = monk(&mut app);
    if let Some(mut transform) = app.world_mut().get_mut::<Transform>(monk) {
        transform.translation = Vec3::new(-300.0, 500.0, 0.0);
    }

    play(&mut app, OUTBOUND_SECONDS * 3.0);

    assert!(!is_flying(&mut app));
    assert!(!is_empty_handed(&mut app));
}

#[test]
fn only_one_paten_flies_at_a_time() {
    let mut app = test_app();
    app.insert_resource(FireIntent(true));
    let mut thrown = Vec::new();
    for _ in 0..400 {
        app.update();
        let flying = patens(&mut app);
        assert!(flying.len() <= 1);
        thrown.extend(flying);
    }
    thrown.dedup();
    assert!(thrown.len() >= 2, "il relance après avoir rattrapé");
}

#[test]
fn the_last_ricochet_sends_it_back() {
    for (level, ricochets) in (0..).zip(RICOCHETS) {
        let upgrades = upgraded(Upgrade::PatenRicochets, level);
        let mut paten = Paten::thrown_from(Vec2::ZERO, Vec2::X, &upgrades);
        for _ in 1..ricochets {
            paten.ricochet(-paten.direction());
            assert!(!paten.is_returning());
        }
        paten.ricochet(-paten.direction());
        assert!(paten.is_returning());
    }
}

#[test]
fn it_strikes_each_enemy_once_until_it_ricochets() {
    let enemy = Entity::PLACEHOLDER;
    let mut paten = Paten::thrown_from(Vec2::ZERO, Vec2::X, &WeaponUpgrades::default());
    assert!(paten.strikes(enemy));
    assert!(!paten.strikes(enemy));
    paten.ricochet(Vec2::NEG_X);
    assert!(paten.strikes(enemy));
}

#[test]
fn a_ricochet_sparks_once() {
    let mut app = test_app();
    throw_once(&mut app);
    let paten = patens(&mut app)[0];
    if let Some(mut paten) = app.world_mut().get_mut::<Paten>(paten) {
        paten.ricochet(Vec2::NEG_X);
    }
    app.update();
    app.update();
    let world = app.world_mut();
    let sparks = world
        .query_filtered::<(), With<OneShotEffect>>()
        .iter(world)
        .count();
    assert_eq!(sparks, 1);
}

#[test]
fn changing_weapon_puts_it_away() {
    let mut app = test_app();
    throw_once(&mut app);
    app.insert_resource(EquippedWeapon::Hosts);
    app.update();
    assert!(!is_flying(&mut app));
    assert!(!is_empty_handed(&mut app));
}

#[test]
fn a_fallen_monk_throws_nothing() {
    let mut app = test_app();
    throw_once(&mut app);
    let monk = monk(&mut app);
    let mut health = Health::new(1.0);
    health.take_damage(1.0);
    app.world_mut()
        .entity_mut(monk)
        .insert((health, KeepWhenDead));
    app.insert_resource(FireIntent(true));

    play(&mut app, 1.0);

    assert!(!is_flying(&mut app));
}
