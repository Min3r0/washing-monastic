//! Tests du goupillon : qui est arrosé, repoussé et lavé.

use std::time::Duration;

use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::combat::{CombatPlugin, KeepWhenDead, MAX_LEVEL, upgraded};
use crate::obstacles::Obstacle;
use crate::sprites::init_sprite_assets;

/// Durée simulée d'une image.
const FRAME: Duration = Duration::from_millis(20);
const ENEMY_HEALTH: f32 = 100.0;
const IN_FRONT: Vec2 = Vec2::new(100.0, 0.0);

/// Le combat, avec un moine en (0, 0) armé du goupillon, qui vise à droite.
fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    init_sprite_assets(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(FireIntent(false))
        .insert_resource(AimIntent::Direction(Vec2::X))
        .insert_resource(EquippedWeapon::Aspergillum)
        .add_plugins(CombatPlugin);
    app.world_mut().spawn((
        AspergillumSwing::default(),
        Team::Monk,
        Transform::default(),
    ));
    app.update(); // Image de démarrage : le temps n'avance pas encore.
    app
}

/// Demande un seul coup et attend que le moine se remette en garde.
fn splash_once(app: &mut App) {
    app.insert_resource(FireIntent(true));
    app.update();
    app.insert_resource(FireIntent(false));
    play(app, 0.7);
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

fn is_washed(app: &App, entity: Entity) -> bool {
    app.world().get::<Washed>(entity).is_some()
}

/// Nombre de dessins de gouttes accrochés à `entity`.
fn drops_around(app: &App, entity: Entity) -> usize {
    app.world()
        .get::<Children>(entity)
        .map_or(0, |children| children.iter().count())
}

#[test]
fn it_hurts_and_pushes_everyone_in_front() {
    let mut app = test_app();
    let near = spawn_target(&mut app, Team::Enemies, IN_FRONT);
    let far = spawn_target(&mut app, Team::Enemies, Vec2::new(160.0, 40.0));
    let behind = spawn_target(&mut app, Team::Enemies, -IN_FRONT);
    let ally = spawn_target(&mut app, Team::Monk, IN_FRONT);

    splash_once(&mut app);

    for enemy in [near, far] {
        assert!((health_lost(&app, enemy) - SPLASH_DAMAGE[0]).abs() < 1e-4);
        assert!(is_washed(&app, enemy));
    }
    let pushed = IN_FRONT + Vec2::X * PUSH_DISTANCE;
    assert!(position_of(&app, near).distance(pushed) < 1e-2);
    for spared in [behind, ally] {
        assert!(health_lost(&app, spared).abs() < 1e-6);
        assert!(!is_washed(&app, spared));
    }
    assert_eq!(position_of(&app, behind), -IN_FRONT);
}

#[test]
fn a_column_keeps_dry_whoever_stands_behind() {
    for is_tall in [true, false] {
        let mut app = test_app();
        app.insert_resource(Obstacles(vec![Obstacle {
            solid: Rect::from_center_size(Vec2::new(50.0, 0.0), Vec2::splat(30.0)),
            is_tall,
        }]));
        let enemy = spawn_target(&mut app, Team::Enemies, IN_FRONT);

        splash_once(&mut app);

        assert_eq!(is_washed(&app, enemy), !is_tall);
    }
}

#[test]
fn a_heavy_enemy_is_washed_but_not_pushed() {
    let mut app = test_app();
    let boss = spawn_target(&mut app, Team::Enemies, IN_FRONT);
    app.world_mut().entity_mut(boss).remove::<Knockback>();

    splash_once(&mut app);

    assert!(is_washed(&app, boss));
    assert_eq!(position_of(&app, boss), IN_FRONT);
}

#[test]
fn washed_enemies_take_more_damage_until_they_dry() {
    let mut app = test_app();
    let enemy = spawn_target(&mut app, Team::Enemies, IN_FRONT);
    let hit = |app: &mut App| {
        let before = health_lost(app, enemy);
        if let Some(mut health) = app.world_mut().get_mut::<Health>(enemy) {
            health.take_damage(2.0);
        }
        health_lost(app, enemy) - before
    };

    splash_once(&mut app);
    assert!((hit(&mut app) - 3.0).abs() < 1e-4);
    assert_eq!(drops_around(&app, enemy), 1);

    play(&mut app, 3.0);
    assert!(!is_washed(&app, enemy));
    assert!((hit(&mut app) - 2.0).abs() < 1e-4);
    assert_eq!(drops_around(&app, enemy), 0);
}

#[test]
fn upgrades_hurt_and_wash_more() {
    for (upgrade, lost) in [
        // Un coup de 4, puis un autre sur un ennemi lavé.
        (Upgrade::AspergillumStrength, 4.0 + 4.0 * 1.5),
        (Upgrade::AspergillumWash, 2.0 + 2.0 * 2.0),
    ] {
        let mut app = test_app();
        app.insert_resource(upgraded(upgrade, MAX_LEVEL));
        let enemy = spawn_target(&mut app, Team::Enemies, Vec2::new(40.0, 0.0));
        splash_once(&mut app);
        splash_once(&mut app);
        assert!((health_lost(&app, enemy) - lost).abs() < 1e-4);
    }
}

#[test]
fn washing_again_lasts_longer_but_is_not_stronger() {
    let mut app = test_app();
    let enemy = spawn_target(&mut app, Team::Enemies, Vec2::new(40.0, 0.0));

    splash_once(&mut app);
    play(&mut app, 1.8);
    splash_once(&mut app);
    // Le premier lavage serait fini, le second dure encore.
    play(&mut app, 1.0);

    assert!(is_washed(&app, enemy));
    assert_eq!(drops_around(&app, enemy), 1);
    assert!((health_lost(&app, enemy) - SPLASH_DAMAGE[0] * 2.5).abs() < 1e-4);
}

#[test]
fn drying_does_not_look_like_a_wound() {
    #[derive(Resource, Default)]
    struct Wounds(usize);
    fn count_wounds(mut wounds: ResMut<Wounds>, changed: Query<(), Changed<Health>>) {
        wounds.0 += changed.iter().count();
    }
    let mut app = test_app();
    app.init_resource::<Wounds>()
        .add_systems(Update, count_wounds.after(CombatSet::Cleanup));
    spawn_target(&mut app, Team::Enemies, IN_FRONT);
    app.update();
    app.insert_resource(Wounds(0));

    splash_once(&mut app);
    play(&mut app, 4.0);

    assert_eq!(app.world().resource::<Wounds>().0, 1);
}

#[test]
fn changing_weapon_stops_the_swing() {
    let mut app = test_app();
    let enemy = spawn_target(&mut app, Team::Enemies, IN_FRONT);
    app.insert_resource(FireIntent(true));
    app.update();
    app.insert_resource(EquippedWeapon::Censer);

    play(&mut app, 1.0);

    assert!(health_lost(&app, enemy).abs() < 1e-6);
}

#[test]
fn a_fallen_monk_splashes_nothing() {
    let mut app = test_app();
    let enemy = spawn_target(&mut app, Team::Enemies, IN_FRONT);
    let world = app.world_mut();
    let monks: Vec<Entity> = world
        .query_filtered::<Entity, With<AspergillumSwing>>()
        .iter(world)
        .collect();
    let mut health = Health::new(1.0);
    health.take_damage(1.0);
    world.entity_mut(monks[0]).insert((health, KeepWhenDead));
    app.insert_resource(FireIntent(true));

    play(&mut app, 1.0);

    assert!(health_lost(&app, enemy).abs() < 1e-6);
}
