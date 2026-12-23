//! Tests du monastère dans le jeu complet (sans fenêtre) : se préparer,
//! partir en run et en revenir.

use std::time::Duration;

use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::stations::{HALL_FLOOR, all_stations};
use super::tree_panel::TreePanel;
use super::*;
use crate::coins::Purse;
use crate::combat::{CombatPlugin, EquippedWeapon, Health, MAX_LEVEL, Upgrade, WeaponUpgrades};
use crate::controls::{AimIntent, ConfirmIntent, FireIntent, MovementIntent, PrayerIntent};
use crate::dungeon::{CurrentFloor, DungeonPlugin, FloorSeed, Room, RoomStatus};
use crate::enemies::EnemiesPlugin;
use crate::faith::FaithPlugin;
use crate::minimap::{Minimap, MinimapPlugin};
use crate::penances::{Penance, Penances};
use crate::player::{Player, PlayerPlugin};
use crate::prayers::{EquippedPrayers, Prayer, PrayersPlugin};
use crate::ranks::{Career, MonkStats, RanksPlugin, Stat};
use crate::run::RunPlugin;
use crate::sprites::init_sprite_assets;

const SEED: u64 = 42;

fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), StatesPlugin));
    init_sprite_assets(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        100,
    )))
    .insert_resource(FloorSeed(SEED))
    .init_resource::<Purse>()
    .init_resource::<MovementIntent>()
    .init_resource::<AimIntent>()
    .init_resource::<FireIntent>()
    .init_resource::<PrayerIntent>()
    .init_resource::<ConfirmIntent>()
    .add_plugins((RunPlugin, CombatPlugin, EnemiesPlugin, PlayerPlugin))
    .add_plugins((DungeonPlugin, FaithPlugin, PrayersPlugin, MinimapPlugin))
    .add_plugins((MonasteryPlugin, RanksPlugin));
    app.update();
    app
}

fn count<C: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query_filtered::<(), With<C>>().iter(world).count()
}

fn run_state(app: &App) -> RunState {
    *app.world().resource::<State<RunState>>().get()
}

fn monk_position(app: &mut App) -> Vec2 {
    let world = app.world_mut();
    world
        .query_filtered::<&Transform, With<Player>>()
        .iter(world)
        .next()
        .map_or(Vec2::NAN, |t| t.translation.truncate())
}

fn stand_at(app: &mut App, position: Vec2) {
    let world = app.world_mut();
    for mut transform in world
        .query_filtered::<&mut Transform, With<Player>>()
        .iter_mut(world)
    {
        transform.translation = position.extend(0.0);
    }
    app.update();
}

fn stand_before(app: &mut App, station: Station) {
    let foot = all_stations()
        .find(|(other, _)| *other == station)
        .map(|(_, foot)| foot);
    let foot = foot.expect("cet endroit existe");
    // Du côté de l'endroit qui donne sur la salle.
    stand_at(app, foot - Vec2::Y * 30.0 * foot.y.signum());
}

fn confirm(app: &mut App) {
    app.insert_resource(ConfirmIntent(true));
    app.update();
    app.insert_resource(ConfirmIntent(false));
    app.update();
}

fn press_slot(app: &mut App, slot: usize) {
    app.world_mut().resource_mut::<PrayerIntent>().recite[slot] = true;
    app.update();
    app.world_mut().resource_mut::<PrayerIntent>().recite[slot] = false;
}

fn leave_for_a_run(app: &mut App) {
    stand_before(app, Station::Door);
    confirm(app);
}

#[test]
fn the_game_starts_in_the_monastery() {
    let mut app = test_app();
    assert_eq!(run_state(&app), RunState::Monastery);
    assert_eq!(count::<Player>(&mut app), 1);
    assert_eq!(count::<StationPanel>(&mut app), 1);
    assert_eq!(count::<DifficultyGauge>(&mut app), 1);
    assert_eq!(count::<Room>(&mut app), 0);
}

#[test]
fn the_monk_stays_inside() {
    let mut app = test_app();
    stand_at(&mut app, Vec2::new(5000.0, -5000.0));
    assert!(HALL_FLOOR.contains(monk_position(&mut app)));
}

#[test]
fn he_takes_the_weapon_he_stands_before() {
    let mut app = test_app();
    stand_before(&mut app, Station::Weapon(EquippedWeapon::Monstrance));
    assert_eq!(
        *app.world().resource::<EquippedWeapon>(),
        EquippedWeapon::Hosts,
        "rien ne change sans valider"
    );

    confirm(&mut app);

    assert_eq!(
        *app.world().resource::<EquippedWeapon>(),
        EquippedWeapon::Monstrance
    );
    assert_eq!(run_state(&app), RunState::Monastery);
}

#[test]
fn he_puts_the_prayer_he_stands_before_in_the_wanted_slot() {
    let mut app = test_app();
    stand_before(&mut app, Station::Prayer(Prayer::Exorcism));

    press_slot(&mut app, 1);

    let equipped = *app.world().resource::<EquippedPrayers>();
    assert_eq!(equipped.get(0), Some(Prayer::Blessing));
    assert_eq!(equipped.get(1), Some(Prayer::Exorcism));
}

fn level(app: &App, upgrade: Upgrade) -> u8 {
    app.world().resource::<WeaponUpgrades>().level(upgrade)
}

fn is_tree_shown(app: &mut App) -> bool {
    let world = app.world_mut();
    world
        .query_filtered::<&Visibility, With<TreePanel>>()
        .iter(world)
        .all(|visibility| *visibility != Visibility::Hidden)
}

#[test]
fn he_buys_the_branch_of_the_key_with_his_coins() {
    let mut app = test_app();
    app.insert_resource(Purse::new(20));
    stand_before(&mut app, Station::Weapon(EquippedWeapon::Paten));

    press_slot(&mut app, 1);
    assert_eq!(level(&app, Upgrade::PatenEdge), 1);
    assert_eq!(level(&app, Upgrade::PatenRicochets), 0);
    assert_eq!(*app.world().resource::<Purse>(), Purse::new(5));
    let prayers = *app.world().resource::<EquippedPrayers>();
    assert_eq!(prayers, EquippedPrayers::default());

    press_slot(&mut app, 1);
    assert_eq!(level(&app, Upgrade::PatenEdge), 1, "trop cher");
    assert_eq!(*app.world().resource::<Purse>(), Purse::new(5));
}

#[test]
fn a_finished_branch_costs_nothing_more() {
    let mut app = test_app();
    app.insert_resource(Purse::new(1000));
    stand_before(&mut app, Station::Weapon(EquippedWeapon::Hosts));
    for _ in 0..MAX_LEVEL {
        press_slot(&mut app, 0);
    }
    let left = *app.world().resource::<Purse>();
    assert_eq!(level(&app, Upgrade::HostFan), MAX_LEVEL);

    press_slot(&mut app, 0);

    assert_eq!(*app.world().resource::<Purse>(), left);
}

#[test]
fn the_tree_only_shows_before_a_weapon() {
    let mut app = test_app();
    assert!(!is_tree_shown(&mut app));
    stand_before(&mut app, Station::Weapon(EquippedWeapon::Hosts));
    assert!(is_tree_shown(&mut app));
    stand_before(&mut app, Station::Prayer(Prayer::Healing));
    assert!(!is_tree_shown(&mut app));
}

#[test]
fn he_sets_the_difficulty_with_the_candles() {
    let mut app = test_app();
    stand_before(&mut app, Station::Penance(Penance::Legion));

    press_slot(&mut app, 1);
    press_slot(&mut app, 1);
    assert_eq!(app.world().resource::<Penances>().level(), 2);
    press_slot(&mut app, 0);

    let penances = *app.world().resource::<Penances>();
    assert_eq!(penances.candles(Penance::Legion), 1);
    assert_eq!(penances.level(), 1);
    let prayers = *app.world().resource::<EquippedPrayers>();
    assert_eq!(prayers, EquippedPrayers::default(), "les prières restent");
}

fn enemies_planned(app: &App) -> usize {
    let floor = &app.world().resource::<CurrentFloor>().0;
    floor.rooms.iter().map(|room| room.encounter.len()).sum()
}

#[test]
fn legion_brings_more_enemies_on_the_same_floor() {
    let mut usual = test_app();
    leave_for_a_run(&mut usual);
    let mut hard = test_app();
    stand_before(&mut hard, Station::Penance(Penance::Legion));
    press_slot(&mut hard, 1);
    leave_for_a_run(&mut hard);

    assert!(enemies_planned(&hard) > enemies_planned(&usual));
    assert_eq!(count::<Room>(&mut hard), count::<Room>(&mut usual));
    assert_eq!(count::<DifficultyGauge>(&mut hard), 0);
}

#[test]
fn mortification_makes_hits_hurt_more() {
    let mut app = test_app();
    stand_before(&mut app, Station::Penance(Penance::Mortification));
    press_slot(&mut app, 1);
    press_slot(&mut app, 1);
    leave_for_a_run(&mut app);

    let world = app.world_mut();
    let mut monks = world.query_filtered::<&mut Health, With<Player>>();
    let mut health = monks.single_mut(world).expect("un seul moine");
    let before = health.current();
    health.take_damage(1.0);

    assert!((before - health.current() - 2.0).abs() < 1e-6);
}

#[test]
fn he_places_and_takes_back_points_before_an_altar() {
    let mut app = test_app();
    let level = |app: &App| app.world().resource::<MonkStats>().level(Stat::Vitality);
    stand_before(&mut app, Station::Stat(Stat::Vitality));
    press_slot(&mut app, 1);
    assert_eq!(level(&app), 0, "un novice n'a pas de point");

    let mut career = Career::default();
    for _ in 0..3 {
        career.finish_run();
    }
    app.insert_resource(career);
    press_slot(&mut app, 1);
    press_slot(&mut app, 1);
    assert_eq!(level(&app), 2);
    press_slot(&mut app, 0);
    assert_eq!(level(&app), 1);

    leave_for_a_run(&mut app);
    let world = app.world_mut();
    let healths: Vec<f32> = world
        .query_filtered::<&Health, With<Player>>()
        .iter(world)
        .map(Health::max)
        .collect();
    assert_eq!(healths, vec![7.0]);
}

#[test]
fn confirming_far_from_everything_does_nothing() {
    let mut app = test_app();
    confirm(&mut app);
    assert_eq!(run_state(&app), RunState::Monastery);
}

#[test]
fn the_door_leads_to_the_floor_of_the_seed() {
    let mut app = test_app();

    leave_for_a_run(&mut app);

    assert_eq!(run_state(&app), RunState::Playing);
    assert_eq!(app.world().resource::<FloorSeed>().0, SEED);
    assert_ne!(count::<Room>(&mut app), 0);
    assert_eq!(count::<Minimap>(&mut app), 1);
    assert_eq!(count::<StationPanel>(&mut app), 0);
    assert_eq!(count::<Player>(&mut app), 1);
}

#[test]
fn a_fallen_monk_comes_back_with_what_he_carried() {
    let mut app = test_app();
    stand_before(&mut app, Station::Weapon(EquippedWeapon::Censer));
    confirm(&mut app);
    leave_for_a_run(&mut app);
    let world = app.world_mut();
    for mut health in world
        .query_filtered::<&mut Health, With<Player>>()
        .iter_mut(world)
    {
        health.take_damage(f32::MAX);
    }
    app.update();
    app.update();
    assert_eq!(run_state(&app), RunState::GameOver);

    confirm(&mut app);

    assert_back_in_the_monastery(&mut app);
    assert_eq!(
        *app.world().resource::<EquippedWeapon>(),
        EquippedWeapon::Censer
    );
}

#[test]
fn a_purified_floor_leads_back_to_the_monastery() {
    let mut app = test_app();
    leave_for_a_run(&mut app);
    confirm(&mut app);
    assert_eq!(
        run_state(&app),
        RunState::Playing,
        "l'étage n'est pas purifié"
    );
    let world = app.world_mut();
    for mut status in world.query::<&mut RoomStatus>().iter_mut(world) {
        *status = RoomStatus::Purified;
    }
    app.update();

    confirm(&mut app);

    assert_back_in_the_monastery(&mut app);
    leave_for_a_run(&mut app);
    assert_eq!(run_state(&app), RunState::Playing);
    assert_ne!(app.world().resource::<FloorSeed>().0, SEED);
}

/// Il ne reste rien de la run, et un seul moine en pleine forme.
fn assert_back_in_the_monastery(app: &mut App) {
    assert_eq!(run_state(app), RunState::Monastery);
    assert!(!app.world().contains_resource::<CurrentFloor>());
    assert_eq!(count::<Room>(app), 0);
    assert_eq!(count::<Minimap>(app), 0);
    let world = app.world_mut();
    let monks: Vec<f32> = world
        .query_filtered::<&Health, With<Player>>()
        .iter(world)
        .map(Health::fraction)
        .collect();
    assert_eq!(monks, vec![1.0]);
}
