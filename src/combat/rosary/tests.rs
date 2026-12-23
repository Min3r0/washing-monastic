//! Tests du chapelet dans le combat : qui est touché, et combien de fois.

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
/// Quatre ennemis à la file : chacun est à portée du précédent.
const ROW: [f32; 4] = [100.0, 220.0, 340.0, 460.0];

/// Le combat, avec un moine en (0, 0) armé du chapelet, qui vise à droite.
fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    init_sprite_assets(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(FireIntent(false))
        .insert_resource(AimIntent::Direction(Vec2::X))
        .insert_resource(EquippedWeapon::Rosary)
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

fn whip_once(app: &mut App) {
    app.insert_resource(FireIntent(true));
    play(app, 0.05);
    app.insert_resource(FireIntent(false));
    play(app, 0.6);
}

fn spawn_row(app: &mut App) -> [Entity; 4] {
    ROW.map(|x| {
        app.world_mut()
            .spawn((
                Hitbox { radius: 18.0 },
                Team::Enemies,
                Health::new(ENEMY_HEALTH),
                Transform::from_xyz(x, 0.0, 0.0),
            ))
            .id()
    })
}

fn lost_by(app: &App, enemies: [Entity; 4]) -> [f32; 4] {
    enemies.map(|enemy| {
        app.world()
            .get::<Health>(enemy)
            .map_or(f32::NAN, |health| health.max() - health.current())
    })
}

#[test]
fn it_bounces_on_three_enemies() {
    let mut app = test_app();
    let row = spawn_row(&mut app);

    whip_once(&mut app);

    let damage = ROSARY_DAMAGE[0];
    assert_eq!(lost_by(&app, row), [damage, damage, damage, 0.0]);
}

#[test]
fn holding_the_button_whips_again_without_charging() {
    let mut app = test_app();
    let row = spawn_row(&mut app);
    app.insert_resource(FireIntent(true));

    play(&mut app, 3.0);

    let whips = lost_by(&app, row)[0] / ROSARY_DAMAGE[0];
    assert!((4.0..=6.0).contains(&whips), "{whips} coups en 3 s");
}

#[test]
fn the_beads_vanish() {
    let mut app = test_app();
    spawn_row(&mut app);

    whip_once(&mut app);

    let world = app.world_mut();
    assert_eq!(world.query::<&Beads>().iter(world).count(), 0);
}

#[test]
fn a_column_stops_it() {
    let mut app = test_app();
    app.insert_resource(Obstacles(vec![Obstacle {
        solid: Rect::from_center_size(Vec2::new(160.0, 0.0), Vec2::splat(30.0)),
        is_tall: true,
    }]));
    let row = spawn_row(&mut app);

    whip_once(&mut app);

    assert_eq!(lost_by(&app, row), [ROSARY_DAMAGE[0], 0.0, 0.0, 0.0]);
}

#[test]
fn upgrades_hurt_more_and_reach_more_enemies() {
    let mut app = test_app();
    app.insert_resource(upgraded(Upgrade::RosaryWeight, MAX_LEVEL));
    let row = spawn_row(&mut app);
    whip_once(&mut app);
    assert!((lost_by(&app, row)[0] - ROSARY_DAMAGE[3]).abs() < 1e-4);

    let mut app = test_app();
    app.insert_resource(upgraded(Upgrade::RosaryLength, MAX_LEVEL));
    let row = spawn_row(&mut app);
    whip_once(&mut app);
    assert!(lost_by(&app, row).iter().all(|lost| *lost > 0.0));
}
