//! Tests de l'ostensoir : le rayon, ce qu'il touche et ce qui l'arrête.

use std::time::Duration;

use bevy::time::TimeUpdateStrategy;

use super::display::BeamPart;
use super::*;
use crate::combat::{CombatPlugin, KeepWhenDead};
use crate::controls::SwitchWeaponIntent;
use crate::sprites::init_sprite_assets;

/// Durée simulée d'une image.
const FRAME: Duration = Duration::from_millis(20);
const ENEMY_HITBOX: Hitbox = Hitbox { radius: 18.0 };
const ENEMY_HEALTH: f32 = 100.0;

/// Le combat, avec un moine en (0, 0) armé de l'ostensoir, qui vise à droite
/// et attaque. Il n'y a pas de murs : ils sont testés avec le donjon.
fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    init_sprite_assets(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(FireIntent(true))
        .insert_resource(AimIntent::Direction(Vec2::X))
        .init_resource::<SwitchWeaponIntent>()
        .insert_resource(EquippedWeapon::Monstrance)
        .add_plugins(CombatPlugin);
    app.world_mut().spawn((
        MonstranceBeam::default(),
        Team::Monk,
        Transform::default(),
        Visibility::default(),
    ));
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

fn play(app: &mut App, seconds: f32) {
    let mut elapsed = 0.0;
    while elapsed < seconds {
        app.update();
        elapsed += FRAME.as_secs_f32();
    }
}

fn health_lost(app: &App, entity: Entity) -> f32 {
    app.world()
        .get::<Health>(entity)
        .map_or(f32::NAN, |health| health.max() - health.current())
}

fn monk(app: &mut App) -> Entity {
    let world = app.world_mut();
    let monks: Vec<Entity> = world
        .query_filtered::<Entity, With<MonstranceBeam>>()
        .iter(world)
        .collect();
    monks[0]
}

/// Le nombre de morceaux du rayon visibles à l'écran.
fn visible_parts(app: &mut App) -> usize {
    let world = app.world_mut();
    world
        .query_filtered::<&Visibility, With<BeamPart>>()
        .iter(world)
        .filter(|visibility| **visibility == Visibility::Visible)
        .count()
}

#[test]
fn it_burns_only_the_first_enemy_in_its_way() {
    let mut app = test_app();
    let first = spawn_target(&mut app, Team::Enemies, Vec2::new(200.0, 10.0));
    let hidden = spawn_target(&mut app, Team::Enemies, Vec2::new(400.0, 0.0));
    let aside = spawn_target(&mut app, Team::Enemies, Vec2::new(100.0, 80.0));
    let behind = spawn_target(&mut app, Team::Enemies, Vec2::new(-100.0, 0.0));
    let ally = spawn_target(&mut app, Team::Monk, Vec2::new(100.0, 0.0));

    play(&mut app, 1.5);

    assert!(health_lost(&app, first) >= 3.0);
    for spared in [hidden, aside, behind, ally] {
        assert!(health_lost(&app, spared).abs() < 1e-6);
    }
}

#[test]
fn once_the_first_enemy_falls_it_reaches_the_next() {
    let mut app = test_app();
    let first = spawn_target(&mut app, Team::Enemies, Vec2::new(200.0, 0.0));
    app.world_mut().entity_mut(first).insert(Health::new(1.0));
    let next = spawn_target(&mut app, Team::Enemies, Vec2::new(400.0, 0.0));

    play(&mut app, 2.0);

    assert!(app.world().get_entity(first).is_err());
    assert!(health_lost(&app, next) >= 1.0);
}

#[test]
fn a_wall_protects_what_is_behind_it() {
    let mut app = test_app();
    app.add_systems(
        Update,
        (|mut beams: Query<&mut MonstranceBeam>| {
            for mut beam in &mut beams {
                beam.block_at(150.0);
            }
        })
        .in_set(CombatSet::MoveProjectiles),
    );
    let before = spawn_target(&mut app, Team::Enemies, Vec2::new(300.0, 0.0));

    play(&mut app, 1.5);

    assert!(health_lost(&app, before).abs() < 1e-6);
}

#[test]
fn it_shows_only_while_it_shines() {
    let mut app = test_app();
    assert_eq!(visible_parts(&mut app), 0, "il lève encore l'ostensoir");
    play(&mut app, 0.5);
    assert_eq!(visible_parts(&mut app), 3);

    app.insert_resource(FireIntent(false));
    play(&mut app, 0.1);
    assert_eq!(visible_parts(&mut app), 0);
}

#[test]
fn it_does_nothing_with_another_weapon_or_once_fallen() {
    for falls in [false, true] {
        let mut app = test_app();
        play(&mut app, 0.5);
        if falls {
            let monk = monk(&mut app);
            let mut health = Health::new(1.0);
            health.take_damage(1.0);
            app.world_mut()
                .entity_mut(monk)
                .insert((health, KeepWhenDead));
        } else {
            app.insert_resource(EquippedWeapon::Censer);
        }
        let enemy = spawn_target(&mut app, Team::Enemies, Vec2::new(200.0, 0.0));

        play(&mut app, 1.5);

        assert!(health_lost(&app, enemy).abs() < 1e-6);
        assert_eq!(visible_parts(&mut app), 0);
    }
}
