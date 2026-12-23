//! Tests de la minicarte dans le jeu complet (sans fenêtre).

use std::time::Duration;

use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::display::{MinimapCorridor, MinimapRoom};
use super::*;
use crate::combat::{CombatPlugin, Health};
use crate::controls::{AimIntent, ConfirmIntent, FireIntent, MovementIntent};
use crate::dungeon::{DungeonPlugin, FloorLayout, FloorSeed};
use crate::enemies::EnemiesPlugin;
use crate::player::PlayerPlugin;
use crate::run::{RunPlugin, RunState, start_in_run};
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
    .init_resource::<MovementIntent>()
    .init_resource::<AimIntent>()
    .init_resource::<FireIntent>()
    .init_resource::<ConfirmIntent>()
    .add_plugins((RunPlugin, CombatPlugin, EnemiesPlugin, PlayerPlugin))
    .add_plugins((DungeonPlugin, MinimapPlugin));
    start_in_run(&mut app);
    app.update();
    app.update();
    app
}

fn floor(app: &App) -> FloorLayout {
    app.world().resource::<CurrentFloor>().0.clone()
}

fn explored(app: &App) -> Vec<bool> {
    app.world().resource::<ExploredRooms>().0.clone()
}

/// Index des salles visibles sur la minicarte, dans l'ordre.
fn visible_rooms(app: &mut App) -> Vec<usize> {
    let world = app.world_mut();
    let mut visible: Vec<usize> = world
        .query::<(&MinimapRoom, &Visibility)>()
        .iter(world)
        .filter(|(_, visibility)| **visibility != Visibility::Hidden)
        .map(|(room, _)| room.index)
        .collect();
    visible.sort_unstable();
    visible
}

fn neighbours_of(floor: &FloorLayout, room: usize) -> Vec<usize> {
    floor
        .corridors
        .iter()
        .filter_map(|corridor| {
            let [(a, _), (b, _)] = corridor.doors;
            match (a == room, b == room) {
                (true, _) => Some(b),
                (_, true) => Some(a),
                _ => None,
            }
        })
        .collect()
}

fn teleport_monk(app: &mut App, position: Vec2) {
    let world = app.world_mut();
    for mut transform in world
        .query_filtered::<&mut Transform, With<Player>>()
        .iter_mut(world)
    {
        transform.translation = position.extend(transform.translation.z);
    }
    app.update();
}

fn count<C: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query_filtered::<(), With<C>>().iter(world).count()
}

#[test]
fn the_minimap_starts_with_the_start_room_and_its_neighbours() {
    let mut app = test_app();
    let floor = floor(&app);

    assert_eq!(count::<Minimap>(&mut app), 1);
    assert_eq!(count::<MinimapRoom>(&mut app), floor.rooms.len());
    assert_eq!(count::<MinimapCorridor>(&mut app), floor.corridors.len());
    let explored = explored(&app);
    assert_eq!(explored.len(), floor.rooms.len());
    assert_eq!(explored.iter().filter(|&&seen| seen).count(), 1);
    assert!(explored[0]);

    let mut expected = neighbours_of(&floor, 0);
    expected.push(0);
    expected.sort_unstable();
    assert_eq!(visible_rooms(&mut app), expected);
}

#[test]
fn entering_a_room_reveals_it_and_its_neighbours() {
    let mut app = test_app();
    let floor = floor(&app);
    let next = neighbours_of(&floor, 0)[0];

    teleport_monk(&mut app, floor.rooms[next].floor.center());

    assert!(explored(&app)[next]);
    let visible = visible_rooms(&mut app);
    for room in neighbours_of(&floor, next) {
        assert!(visible.contains(&room), "salle {room} pas révélée");
    }
}

#[test]
fn a_new_run_gets_a_fresh_minimap() {
    let mut app = test_app();
    let floor_before = floor(&app);
    let next = neighbours_of(&floor_before, 0)[0];
    teleport_monk(&mut app, floor_before.rooms[next].floor.center());

    let world = app.world_mut();
    for mut health in world
        .query_filtered::<&mut Health, With<Player>>()
        .iter_mut(world)
    {
        health.take_damage(f32::MAX);
    }
    app.update();
    app.update();
    assert_eq!(
        *app.world().resource::<State<RunState>>().get(),
        RunState::GameOver
    );
    app.insert_resource(ConfirmIntent(true));
    app.update();
    app.update();
    app.insert_resource(ConfirmIntent(false));
    assert_eq!(count::<Minimap>(&mut app), 0, "pas de carte au monastère");
    app.world_mut()
        .resource_mut::<NextState<RunState>>()
        .set(RunState::Playing);
    app.update();
    app.update();

    let floor_after = floor(&app);
    assert_eq!(count::<Minimap>(&mut app), 1);
    assert_eq!(count::<MinimapRoom>(&mut app), floor_after.rooms.len());
    let explored = explored(&app);
    assert_eq!(explored.len(), floor_after.rooms.len());
    assert_eq!(explored.iter().filter(|&&seen| seen).count(), 1);
}
