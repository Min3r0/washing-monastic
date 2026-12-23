//! Tests du missel : bloquer, renvoyer et frapper.

use std::time::Duration;

use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::combat::{CombatPlugin, ContactDamage, MAX_LEVEL, upgraded};
use crate::sprites::init_sprite_assets;

/// Durée simulée d'une image.
const FRAME: Duration = Duration::from_millis(20);
const HEALTH: f32 = 100.0;

/// Le combat, avec un moine en (0, 0) armé du missel, qui vise à droite.
fn test_app() -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    init_sprite_assets(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(FireIntent(false))
        .insert_resource(AimIntent::Direction(Vec2::X))
        .insert_resource(EquippedWeapon::Missal)
        .add_plugins(CombatPlugin);
    let monk = app
        .world_mut()
        .spawn((
            MissalGuard::default(),
            Team::Monk,
            Hitbox { radius: 20.0 },
            Health::new(HEALTH),
            Transform::default(),
        ))
        .id();
    app.update(); // Image de démarrage : le temps n'avance pas encore.
    (app, monk)
}

fn play(app: &mut App, seconds: f32) {
    let mut elapsed = 0.0;
    while elapsed < seconds {
        app.update();
        elapsed += FRAME.as_secs_f32();
    }
}

fn hold(app: &mut App, seconds: f32) {
    app.insert_resource(FireIntent(true));
    play(app, seconds);
}

/// Un maléfice en `position`, qui vole vers le moine.
fn spawn_curse(app: &mut App, position: Vec2) -> Entity {
    app.world_mut()
        .spawn((
            Projectile {
                velocity: -position.normalize() * 300.0,
                remaining_lifetime: 2.0,
                damage: 1.0,
            },
            Team::Enemies,
            Hitbox { radius: 6.0 },
            SpriteAnimation::default(),
            Transform::from_translation(position.extend(0.0)),
        ))
        .id()
}

fn spawn_enemy(app: &mut App, position: Vec2) -> Entity {
    app.world_mut()
        .spawn((
            Hitbox { radius: 18.0 },
            Team::Enemies,
            Health::new(HEALTH),
            Knockback::default(),
            ContactDamage { damage: 1.0 },
            Transform::from_translation(position.extend(0.0)),
        ))
        .id()
}

fn health_lost(app: &App, entity: Entity) -> f32 {
    app.world()
        .get::<Health>(entity)
        .map_or(f32::NAN, |health| health.max() - health.current())
}

#[test]
fn an_open_missal_stops_curses_from_the_front_only() {
    let (mut app, monk) = test_app();
    hold(&mut app, 0.6);

    let front = spawn_curse(&mut app, Vec2::new(100.0, 0.0));
    play(&mut app, 0.6);
    assert!(app.world().get_entity(front).is_err());
    assert!(health_lost(&app, monk).abs() < 1e-6);

    spawn_curse(&mut app, Vec2::new(-100.0, 0.0));
    play(&mut app, 0.6);
    assert!((health_lost(&app, monk) - 1.0).abs() < 1e-6);
}

#[test]
fn raising_it_just_in_time_returns_the_curse() {
    let (mut app, monk) = test_app();
    let shooter = spawn_enemy(&mut app, Vec2::new(300.0, 0.0));
    spawn_curse(&mut app, Vec2::new(70.0, 0.0));

    hold(&mut app, 1.0);

    assert!((health_lost(&app, shooter) - PARRY_DAMAGE[0]).abs() < 1e-4);
    assert!(health_lost(&app, monk).abs() < 1e-6);
}

#[test]
fn raising_it_strikes_and_pushes_whoever_is_in_front_once() {
    let (mut app, monk) = test_app();
    let front = spawn_enemy(&mut app, Vec2::new(60.0, 0.0));
    let behind = spawn_enemy(&mut app, Vec2::new(-60.0, 0.0));

    hold(&mut app, 1.0);

    assert!((health_lost(&app, front) - PARRY_DAMAGE[0]).abs() < 1e-4);
    let position = app
        .world()
        .get::<Transform>(front)
        .map_or(0.0, |transform| transform.translation.x);
    assert!((position - 60.0 - PUSH_DISTANCE).abs() < 1e-2);
    assert!(health_lost(&app, behind).abs() < 1e-6);
    assert!(health_lost(&app, monk).abs() < 1e-6);
}

#[test]
fn claws_do_not_go_through_the_shield() {
    let (mut app, monk) = test_app();
    hold(&mut app, 0.6);
    // Il arrive après la parade : il n'est que bloqué.
    let enemy = spawn_enemy(&mut app, Vec2::new(38.0, 0.0));
    play(&mut app, 0.5);
    assert!(health_lost(&app, enemy).abs() < 1e-6);
    assert!(health_lost(&app, monk).abs() < 1e-6);

    app.insert_resource(FireIntent(false));
    play(&mut app, 0.3);
    assert!(health_lost(&app, monk) > 0.0);
}

#[test]
fn he_is_slower_behind_his_shield() {
    let (mut app, monk) = test_app();
    let pace = |app: &App| app.world().get::<MissalGuard>(monk).map(MissalGuard::pace);
    assert_eq!(pace(&app), Some(1.0));
    hold(&mut app, 0.5);
    assert_eq!(pace(&app), Some(GUARD_PACE));
}

#[test]
fn upgrades_give_more_time_and_more_strength() {
    let (mut app, _) = test_app();
    app.insert_resource(upgraded(Upgrade::MissalVerse, MAX_LEVEL));
    let enemy = spawn_enemy(&mut app, Vec2::new(60.0, 0.0));
    hold(&mut app, 0.5);
    assert!((health_lost(&app, enemy) - PARRY_DAMAGE[3]).abs() < 1e-4);

    for (level, is_returned) in [(0, false), (MAX_LEVEL, true)] {
        let (mut app, _) = test_app();
        app.insert_resource(upgraded(Upgrade::MissalParry, level));
        let shooter = spawn_enemy(&mut app, Vec2::new(400.0, 0.0));
        // Il touche le bouclier un tiers de seconde après le début du geste.
        spawn_curse(&mut app, Vec2::new(150.0, 0.0));
        hold(&mut app, 1.5);
        assert_eq!(health_lost(&app, shooter) > 0.0, is_returned);
    }
}
