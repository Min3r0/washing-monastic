//! Tests du donjon complet : un moine, des ennemis et un étage généré.

use std::time::Duration;

use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::coins::CoinReward;
use crate::combat::{CombatPlugin, Health};
use crate::controls::{AimIntent, ConfirmIntent, FireIntent, MovementIntent};
use crate::enemies::{Charger, EnemiesPlugin, Enemy};
use crate::player::{Player, PlayerPlugin};
use crate::run::{RunPlugin, start_in_run};
use crate::sprites::{OneShotEffect, init_sprite_assets};

/// Graine fixe : les tests voient toujours le même étage.
const SEED: u64 = 42;
const FRAME: Duration = Duration::from_millis(100);

fn test_app() -> App {
    test_app_with(SEED)
}

fn test_app_with(seed: u64) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    init_sprite_assets(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .insert_resource(FloorSeed(seed))
        .init_resource::<MovementIntent>()
        .init_resource::<AimIntent>()
        .init_resource::<FireIntent>()
        .init_resource::<ConfirmIntent>()
        .add_plugins((StatesPlugin, RunPlugin))
        .add_plugins((CombatPlugin, EnemiesPlugin, PlayerPlugin, DungeonPlugin));
    start_in_run(&mut app);
    app.update();
    app
}

fn layout(app: &App) -> FloorLayout {
    app.world().resource::<CurrentFloor>().0.clone()
}

fn status_of(app: &mut App, index: usize) -> Option<RoomStatus> {
    let world = app.world_mut();
    world
        .query::<(&Room, &RoomStatus)>()
        .iter(world)
        .find(|(room, _)| room.index == index)
        .map(|(_, status)| *status)
}

fn set_room_status(app: &mut App, index: usize, new_status: RoomStatus) {
    let world = app.world_mut();
    for (room, mut status) in world.query::<(&Room, &mut RoomStatus)>().iter_mut(world) {
        if room.index == index {
            *status = new_status;
        }
    }
}

fn teleport_player(app: &mut App, position: Vec2) {
    let world = app.world_mut();
    for mut transform in world
        .query_filtered::<&mut Transform, With<Player>>()
        .iter_mut(world)
    {
        transform.translation = position.extend(0.0);
    }
}

fn player_position(app: &mut App) -> Vec2 {
    let world = app.world_mut();
    world
        .query_filtered::<&Transform, With<Player>>()
        .iter(world)
        .next()
        .map_or(Vec2::NAN, |t| t.translation.truncate())
}

fn enemy_count(app: &mut App) -> usize {
    let world = app.world_mut();
    world
        .query_filtered::<(), With<Enemy>>()
        .iter(world)
        .count()
}

fn despawn_all_enemies(app: &mut App) {
    let world = app.world_mut();
    let enemies: Vec<Entity> = world
        .query_filtered::<Entity, With<Enemy>>()
        .iter(world)
        .collect();
    for enemy in enemies {
        world.despawn(enemy);
    }
}

fn effect_count(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&OneShotEffect>().iter(world).count()
}

fn visible_doors(app: &mut App) -> Vec<usize> {
    let world = app.world_mut();
    world
        .query::<(&Door, &Visibility)>()
        .iter(world)
        .filter(|(_, visibility)| **visibility != Visibility::Hidden)
        .map(|(door, _)| door.room)
        .collect()
}

/// Les salles encore fermées par la grande porte du boss.
fn sealed_gates(app: &mut App) -> Vec<usize> {
    let world = app.world_mut();
    world
        .query::<&BossGate>()
        .iter(world)
        .map(|gate| gate.room)
        .collect()
}

/// Index d'une salle de combat de l'étage de test.
fn combat_room(app: &App) -> usize {
    layout(app)
        .rooms
        .iter()
        .position(|room| room.kind == RoomKind::Combat)
        .unwrap_or(0)
}

/// Index de la salle du boss de l'étage de test.
fn boss_room(app: &App) -> usize {
    layout(app)
        .rooms
        .iter()
        .position(|room| room.kind == RoomKind::Boss)
        .unwrap_or(0)
}

/// Purifie toutes les salles sauf celle du boss.
fn purify_all_but_boss(app: &mut App) {
    let boss = boss_room(app);
    for index in (0..layout(app).rooms.len()).filter(|&index| index != boss) {
        set_room_status(app, index, RoomStatus::Purified);
    }
}

fn run_for(app: &mut App, seconds: f32) {
    let mut elapsed = 0.0;
    while elapsed <= seconds {
        app.update();
        elapsed += FRAME.as_secs_f32();
    }
}

#[test]
fn floor_appears_with_a_purified_start_room() {
    let mut app = test_app();
    let floor = layout(&app);
    assert!((5..=8).contains(&floor.rooms.len()));
    assert_eq!(status_of(&mut app, 0), Some(RoomStatus::Purified));
    let boss = boss_room(&app);
    for index in 1..floor.rooms.len() {
        let expected = if index == boss {
            RoomStatus::Sealed
        } else {
            RoomStatus::Dormant
        };
        assert_eq!(status_of(&mut app, index), Some(expected));
    }
    assert_eq!(enemy_count(&mut app), 0, "pas d'ennemis avant d'entrer");
    assert_eq!(visible_doors(&mut app).len(), 0, "pas de combat au départ");
    assert_eq!(sealed_gates(&mut app), vec![boss]);
}

#[test]
fn entering_a_room_closes_its_doors_then_brings_enemies() {
    let mut app = test_app();
    let index = combat_room(&app);
    let room = layout(&app).rooms[index].clone();

    teleport_player(&mut app, room.floor.center());
    app.update();

    assert!(matches!(
        status_of(&mut app, index),
        Some(RoomStatus::Closing { .. })
    ));
    let doors = visible_doors(&mut app);
    assert_ne!(doors.len(), 0);
    assert!(doors.iter().all(|&room| room == index));
    let area = app.world().resource::<WalkableArea>().clone();
    assert_eq!(area, WalkableArea::single_room(&layout(&app), index));

    run_for(&mut app, 1.0);
    assert_eq!(status_of(&mut app, index), Some(RoomStatus::Fighting));
    assert!(enemy_count(&mut app) > 0);
}

#[test]
fn clearing_a_room_purifies_it_and_opens_the_doors() {
    let mut app = test_app();
    let index = combat_room(&app);
    let center = layout(&app).rooms[index].floor.center();
    teleport_player(&mut app, center);
    run_for(&mut app, 1.0);

    despawn_all_enemies(&mut app);
    app.update();

    assert_eq!(status_of(&mut app, index), Some(RoomStatus::Purified));
    let boss = boss_room(&app);
    assert_eq!(visible_doors(&mut app).len(), 0);
    assert_eq!(sealed_gates(&mut app), vec![boss]);
    let area = app.world().resource::<WalkableArea>().clone();
    assert_eq!(area, WalkableArea::floor_without_room(&layout(&app), boss));
}

#[test]
fn the_boss_room_stays_sealed_while_a_room_is_left() {
    let mut app = test_app();
    let boss = boss_room(&app);
    let last = combat_room(&app);
    purify_all_but_boss(&mut app);
    set_room_status(&mut app, last, RoomStatus::Dormant);
    app.update();
    assert_eq!(status_of(&mut app, boss), Some(RoomStatus::Sealed));

    let boss_floor = layout(&app).rooms[boss].floor;
    teleport_player(&mut app, boss_floor.center());
    run_for(&mut app, 1.0);

    assert!(!boss_floor.contains(player_position(&mut app)));
    assert_eq!(status_of(&mut app, boss), Some(RoomStatus::Sealed));
    assert_eq!(enemy_count(&mut app), 0);
}

#[test]
fn purifying_every_other_room_opens_the_boss_room() {
    let mut app = test_app();
    let boss = boss_room(&app);
    purify_all_but_boss(&mut app);
    app.update();

    assert_eq!(status_of(&mut app, boss), Some(RoomStatus::Dormant));
    assert_eq!(sealed_gates(&mut app).len(), 0);
    let area = app.world().resource::<WalkableArea>().clone();
    assert_eq!(area, WalkableArea::whole_floor(&layout(&app)));

    let center = layout(&app).rooms[boss].floor.center();
    teleport_player(&mut app, center);
    run_for(&mut app, 1.0);
    assert_eq!(status_of(&mut app, boss), Some(RoomStatus::Fighting));
}

#[test]
fn a_seal_marks_each_arrival_before_the_enemies() {
    let mut app = test_app();
    let index = combat_room(&app);
    let room = layout(&app).rooms[index].clone();
    assert_eq!(effect_count(&mut app), 0);

    teleport_player(&mut app, room.floor.center());
    app.update();

    assert_eq!(effect_count(&mut app), room.encounter.len());
    assert_eq!(enemy_count(&mut app), 0);
}

#[test]
fn purifying_a_room_spreads_light_and_dissolves_each_barrier() {
    let mut app = test_app();
    let index = combat_room(&app);
    let doors = layout::doors_of(&layout(&app).corridors, index).count();

    set_room_status(&mut app, index, RoomStatus::Purified);
    app.update();

    assert_eq!(effect_count(&mut app), 1 + doors);
}

#[test]
fn the_monk_cannot_leave_a_closed_room() {
    let mut app = test_app();
    let index = combat_room(&app);
    let room = layout(&app).rooms[index].floor;
    teleport_player(&mut app, room.center());
    app.update();

    teleport_player(&mut app, room.max + Vec2::splat(200.0));
    app.update();

    assert!(room.contains(player_position(&mut app)));
}

#[test]
fn purifying_every_room_announces_the_end_of_the_floor() {
    let mut app = test_app();
    let count = layout(&app).rooms.len();
    for index in 1..count - 1 {
        set_room_status(&mut app, index, RoomStatus::Purified);
    }
    app.update();
    let world = app.world_mut();
    assert_eq!(
        world.query::<&FloorPurifiedBanner>().iter(world).count(),
        0,
        "il reste une salle"
    );

    set_room_status(&mut app, count - 1, RoomStatus::Purified);
    app.update();
    let world = app.world_mut();
    assert_eq!(world.query::<&FloorPurifiedBanner>().iter(world).count(), 1);
}

#[test]
fn seed_label_shows_the_seed() {
    let mut app = test_app();
    let world = app.world_mut();
    let labels: Vec<String> = world
        .query_filtered::<&Text, With<SeedLabel>>()
        .iter(world)
        .map(|text| text.0.clone())
        .collect();
    assert_eq!(labels, vec![format!("Graine : {SEED} - Difficulte : 0")]);
}

#[test]
fn seed_can_be_given_on_the_command_line() {
    let args = |list: &[&str]| list.iter().map(ToString::to_string).collect::<Vec<_>>();
    assert_eq!(
        FloorSeed::from_args(args(&["123456"]).into_iter()),
        Some(FloorSeed(123_456))
    );
    assert_eq!(FloorSeed::from_args(args(&["abc"]).into_iter()), None);
    assert_eq!(FloorSeed::from_args(args(&[]).into_iter()), None);
}

#[test]
fn random_seeds_are_short() {
    assert!(FloorSeed::default().0 < RANDOM_SEED_LIMIT);
}

/// Donne au moine assez de vie pour que la run ne s'arrête pas.
fn make_monk_tough(app: &mut App) {
    let world = app.world_mut();
    for mut health in world
        .query_filtered::<&mut Health, With<Player>>()
        .iter_mut(world)
    {
        *health = Health::new(1000.0);
    }
}

/// La distance entre le moine et le fonceur le plus loin de lui, ou `None` s'il n'y
/// a pas de fonceur. Ceux qu'un fossoyeur déterre, sans récompense, ne comptent pas :
/// ils peuvent venir d'arriver.
fn farthest_charger(app: &mut App) -> Option<f32> {
    let monk = player_position(app);
    let world = app.world_mut();
    world
        .query_filtered::<&Transform, (With<Charger>, With<CoinReward>)>()
        .iter(world)
        .map(|transform| transform.translation.truncate().distance(monk))
        .max_by(f32::total_cmp)
}

#[test]
fn chargers_reach_the_monk_behind_any_obstacle() {
    /// Assez pour traverser la plus grande salle en faisant un détour.
    const SECONDS: f32 = 12.0;
    /// Le fonceur s'arrête à 38 pixels du moine.
    const CONTACT: f32 = 40.0;
    let mut rooms_tried = 0;
    for seed in 0..12 {
        let rooms = FloorLayout::generate(seed).rooms;
        for (index, room) in rooms.iter().enumerate() {
            let Some(spot) = room.obstacles.first() else {
                continue;
            };
            let mut app = test_app_with(seed);
            // Collé derrière l'obstacle, contre son bord bas.
            let shelter = spot.center - Vec2::new(0.0, 45.0);
            teleport_player(&mut app, shelter);
            make_monk_tough(&mut app);
            run_for(&mut app, SECONDS);

            assert!(room.floor.contains(player_position(&mut app)));
            if let Some(distance) = farthest_charger(&mut app) {
                rooms_tried += 1;
                assert!(
                    distance < CONTACT,
                    "graine {seed}, salle {index} : {distance}"
                );
            }
        }
    }
    assert!(rooms_tried > 10, "{rooms_tried} salles essayées");
}

#[test]
fn no_obstacle_follows_the_monk_home() {
    // La graine 3 donne un étage qui a des obstacles.
    let mut app = test_app_with(3);
    assert_ne!(*app.world().resource::<Obstacles>(), Obstacles::default());

    app.world_mut()
        .resource_mut::<NextState<RunState>>()
        .set(RunState::Monastery);
    app.update();

    assert_eq!(*app.world().resource::<Obstacles>(), Obstacles::default());
}
