//! Tests de la crosse : qui est touché, ramené et étourdi.

use std::time::Duration;

use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::combat::{CombatPlugin, ContactDamage, MAX_LEVEL, WeaponSwing, upgraded};
use crate::controls::{AimIntent, FireIntent};
use crate::obstacles::Obstacle;
use crate::sprites::init_sprite_assets;

/// Durée simulée d'une image.
const FRAME: Duration = Duration::from_millis(20);
const ENEMY_HEALTH: f32 = 100.0;
const IN_FRONT: Vec2 = Vec2::new(100.0, 0.0);

/// Le combat, avec un moine en (0, 0) armé de la crosse, qui vise à droite.
fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    init_sprite_assets(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(FireIntent(false))
        .insert_resource(AimIntent::Direction(Vec2::X))
        .insert_resource(EquippedWeapon::Crosier)
        .add_plugins(CombatPlugin);
    app.world_mut()
        .spawn((WeaponSwing::default(), Team::Monk, Transform::default()));
    app.update(); // Image de démarrage : le temps n'avance pas encore.
    app
}

/// Tient le bouton `seconds` secondes, puis le relâche.
fn hold(app: &mut App, seconds: f32) {
    app.insert_resource(FireIntent(true));
    play(app, seconds);
    app.insert_resource(FireIntent(false));
}

fn play(app: &mut App, seconds: f32) {
    let mut elapsed = 0.0;
    while elapsed < seconds {
        app.update();
        elapsed += FRAME.as_secs_f32();
    }
}

fn quick_blow(app: &mut App) {
    hold(app, 0.05);
    play(app, 0.5);
}

fn charged_blow(app: &mut App) {
    hold(app, 0.7);
    play(app, 0.3);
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

fn distance_of(app: &App, entity: Entity) -> f32 {
    app.world()
        .get::<Transform>(entity)
        .map_or(f32::NAN, |transform| {
            transform.translation.truncate().length()
        })
}

fn is_stunned(app: &App, entity: Entity) -> bool {
    app.world().get::<Stunned>(entity).is_some()
}

#[test]
fn a_quick_blow_hooks_those_in_front() {
    let mut app = test_app();
    let front = spawn_enemy(&mut app, IN_FRONT);
    let aside = spawn_enemy(&mut app, Vec2::new(70.0, 70.0));
    let behind = spawn_enemy(&mut app, -IN_FRONT);

    quick_blow(&mut app);

    for hooked in [front, aside] {
        assert!((health_lost(&app, hooked) - CROSIER_DAMAGE[0]).abs() < 1e-4);
        assert!((distance_of(&app, hooked) - HOOKED_DISTANCE).abs() < 1e-2);
        assert!(is_stunned(&app, hooked));
    }
    assert!(health_lost(&app, behind).abs() < 1e-6);
    assert!(!is_stunned(&app, behind));
}

#[test]
fn a_charged_blow_strikes_all_around_without_pulling() {
    let mut app = test_app();
    let enemies = [IN_FRONT, -IN_FRONT, Vec2::new(0.0, 100.0)]
        .map(|position| spawn_enemy(&mut app, position));

    charged_blow(&mut app);

    for enemy in enemies {
        let expected = CROSIER_DAMAGE[0] * CHARGED_FACTOR;
        assert!((health_lost(&app, enemy) - expected).abs() < 1e-4);
        assert!((distance_of(&app, enemy) - 100.0).abs() < 1e-2);
        assert!(is_stunned(&app, enemy));
    }
}

#[test]
fn an_enemy_already_close_is_not_pushed_away() {
    assert_eq!(pull_towards(Vec2::ZERO, Vec2::new(30.0, 0.0)), Vec2::ZERO);
}

#[test]
fn a_column_protects_whoever_stands_behind() {
    let mut app = test_app();
    app.insert_resource(Obstacles(vec![Obstacle {
        solid: Rect::from_center_size(Vec2::new(50.0, 0.0), Vec2::splat(30.0)),
        is_tall: true,
    }]));
    let enemy = spawn_enemy(&mut app, IN_FRONT);

    quick_blow(&mut app);

    assert!(health_lost(&app, enemy).abs() < 1e-6);
}

#[test]
fn a_heavy_enemy_is_only_hurt() {
    let mut app = test_app();
    let boss = spawn_enemy(&mut app, IN_FRONT);
    app.world_mut().entity_mut(boss).remove::<Knockback>();

    quick_blow(&mut app);

    assert!(health_lost(&app, boss) > 0.0);
    assert!((distance_of(&app, boss) - 100.0).abs() < 1e-6);
    assert!(!is_stunned(&app, boss));
}

#[test]
fn a_stunned_enemy_does_not_claw_until_it_wakes() {
    let mut app = test_app();
    let monk = app
        .world_mut()
        .spawn((
            Hitbox { radius: 20.0 },
            Team::Monk,
            Health::new(ENEMY_HEALTH),
            Transform::from_xyz(500.0, 0.0, 0.0),
        ))
        .id();
    let enemy = spawn_enemy(&mut app, Vec2::new(510.0, 0.0));
    app.world_mut()
        .entity_mut(enemy)
        .insert((ContactDamage { damage: 1.0 }, Stunned::lasting(0.5)));

    play(&mut app, 0.4);
    assert!(health_lost(&app, monk).abs() < 1e-6);

    play(&mut app, 0.3);
    assert!(health_lost(&app, monk) > 0.0);
}

#[test]
fn upgrades_hurt_more_and_stun_longer() {
    let mut app = test_app();
    app.insert_resource(upgraded(Upgrade::CrosierWeight, MAX_LEVEL));
    let enemy = spawn_enemy(&mut app, IN_FRONT);
    quick_blow(&mut app);
    assert!((health_lost(&app, enemy) - CROSIER_DAMAGE[3]).abs() < 1e-4);

    let mut app = test_app();
    app.insert_resource(upgraded(Upgrade::CrosierStun, MAX_LEVEL));
    let enemy = spawn_enemy(&mut app, IN_FRONT);
    quick_blow(&mut app);
    play(&mut app, STUN_SECONDS[0]);
    assert!(is_stunned(&app, enemy));
}
