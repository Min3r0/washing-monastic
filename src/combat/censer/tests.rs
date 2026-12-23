//! Tests de l'encensoir : les coups à chaque tour et les nuages d'encens.

use std::time::Duration;

use bevy::time::TimeUpdateStrategy;

use super::incense::IncenseCloud;
use super::*;
use crate::combat::{CombatPlugin, MAX_LEVEL, upgraded};
use crate::controls::AimIntent;
use crate::sprites::init_sprite_assets;

/// Durée simulée d'une image.
const FRAME: Duration = Duration::from_millis(20);
const ENEMY_HITBOX: Hitbox = Hitbox { radius: 18.0 };
const ENEMY_HEALTH: f32 = 100.0;

/// Le combat, avec un moine en (0, 0) armé de l'encensoir.
fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    init_sprite_assets(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(FireIntent(true))
        .init_resource::<AimIntent>()
        .insert_resource(EquippedWeapon::Censer)
        .add_plugins(CombatPlugin);
    app.world_mut()
        .spawn((CenserSwing::default(), Team::Monk, Transform::default()));
    app.update(); // Image de démarrage : le temps n'avance pas encore.
    app
}

fn spawn_target(app: &mut App, team: Team, position: Vec2) -> Entity {
    app.world_mut()
        .spawn((
            ENEMY_HITBOX,
            team,
            Health::new(ENEMY_HEALTH),
            Transform::from_translation(position.extend(0.0)),
        ))
        .id()
}

/// Fait passer `turns` tours d'encensoir.
fn play_turns(app: &mut App, turns: f32) {
    let mut elapsed = 0.0;
    while elapsed < turns * TURN_SECONDS {
        app.update();
        elapsed += FRAME.as_secs_f32();
    }
}

fn health_lost(app: &App, entity: Entity) -> f32 {
    app.world()
        .get::<Health>(entity)
        .map_or(f32::NAN, |health| health.max() - health.current())
}

fn count<C: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query_filtered::<(), With<C>>().iter(world).count()
}

/// Retire les nuages, pour ne mesurer que les coups de l'encensoir.
fn without_incense(app: &mut App) {
    app.add_systems(
        PostUpdate,
        |mut commands: Commands, clouds: Query<Entity, With<IncenseCloud>>| {
            for cloud in &clouds {
                commands.entity(cloud).despawn();
            }
        },
    );
}

#[test]
fn each_turn_hits_every_enemy_in_reach_once() {
    let mut app = test_app();
    without_incense(&mut app);
    // Tout autour du moine, sauf au point de départ : on compte des tours entiers.
    let around = [Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].map(|side| side * 70.0);
    let enemies = around.map(|position| spawn_target(&mut app, Team::Enemies, position));

    play_turns(&mut app, 3.0);

    for enemy in enemies {
        assert!((health_lost(&app, enemy) - 3.0 * CENSER_DAMAGE[0]).abs() < 1e-4);
    }
}

#[test]
fn it_spares_distant_enemies_and_allies() {
    let mut app = test_app();
    without_incense(&mut app);
    let distant = spawn_target(&mut app, Team::Enemies, Vec2::new(-150.0, 0.0));
    let ally = spawn_target(&mut app, Team::Monk, Vec2::new(-50.0, 0.0));

    play_turns(&mut app, 2.0);

    assert!(health_lost(&app, distant).abs() < 1e-6);
    assert!(health_lost(&app, ally).abs() < 1e-6);
}

#[test]
fn it_does_nothing_without_attacking_or_with_another_weapon() {
    for (fire, weapon) in [
        (FireIntent(false), EquippedWeapon::Censer),
        (FireIntent(true), EquippedWeapon::Hosts),
    ] {
        let mut app = test_app();
        app.insert_resource(fire).insert_resource(weapon);
        let enemy = spawn_target(&mut app, Team::Enemies, Vec2::new(-70.0, 0.0));

        play_turns(&mut app, 2.0);

        assert!(health_lost(&app, enemy).abs() < 1e-6);
        assert_eq!(count::<IncenseCloud>(&mut app), 0);
    }
}

#[test]
fn a_fallen_monk_stops_swinging() {
    let mut app = test_app();
    let mut health = Health::new(1.0);
    health.take_damage(1.0);
    let world = app.world_mut();
    let monks: Vec<Entity> = world
        .query_filtered::<Entity, With<CenserSwing>>()
        .iter(world)
        .collect();
    for monk in monks {
        world
            .entity_mut(monk)
            .insert((health, crate::combat::KeepWhenDead));
    }

    play_turns(&mut app, 1.0);

    assert_eq!(count::<IncenseCloud>(&mut app), 0);
}

#[test]
fn clouds_appear_then_fade_away() {
    let mut app = test_app();
    play_turns(&mut app, 2.0);
    assert!(count::<IncenseCloud>(&mut app) > 2);

    app.insert_resource(FireIntent(false));
    play_turns(&mut app, 4.0);

    assert_eq!(count::<IncenseCloud>(&mut app), 0);
}

#[test]
fn a_heavier_censer_hits_harder() {
    let mut app = test_app();
    without_incense(&mut app);
    app.insert_resource(upgraded(Upgrade::CenserWeight, MAX_LEVEL));
    let enemy = spawn_target(&mut app, Team::Enemies, Vec2::new(-70.0, 0.0));

    play_turns(&mut app, 1.0);

    assert!((health_lost(&app, enemy) - CENSER_DAMAGE[3]).abs() < 1e-4);
}

#[test]
fn upgraded_clouds_last_longer() {
    let clouds_left = |upgrades: WeaponUpgrades| {
        let mut app = test_app();
        app.insert_resource(upgrades);
        play_turns(&mut app, 2.0);
        app.insert_resource(FireIntent(false));
        play_turns(&mut app, 4.0);
        count::<IncenseCloud>(&mut app)
    };
    assert_eq!(clouds_left(WeaponUpgrades::default()), 0);
    assert_ne!(clouds_left(upgraded(Upgrade::CenserIncense, MAX_LEVEL)), 0);
}

#[test]
fn incense_burns_and_slows_only_the_enemies_inside() {
    let mut app = test_app();
    app.insert_resource(FireIntent(false));
    let place = Vec2::new(500.0, 0.0);
    let inside = spawn_target(&mut app, Team::Enemies, place);
    let monk = spawn_target(&mut app, Team::Monk, place);
    let outside = spawn_target(&mut app, Team::Enemies, -place);
    let clips = app.world().resource::<IncenseClips>();
    let cloud = incense_cloud(clips, place, CLOUD_LIFETIME[0]);
    let cloud = app.world_mut().spawn(cloud).id();

    play_turns(&mut app, 2.0);

    assert!(health_lost(&app, inside) >= 1.0);
    assert!(app.world().get::<Incensed>(inside).is_some());
    assert!(health_lost(&app, monk).abs() < 1e-6);
    assert!(health_lost(&app, outside).abs() < 1e-6);

    app.world_mut().despawn(cloud);
    app.update();
    assert!(app.world().get::<Incensed>(inside).is_none());
}
