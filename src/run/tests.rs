//! Tests de la run : mort du moine, écran de fin et départ pour un nouvel étage.

use std::time::Duration;

use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::combat::{CombatPlugin, Health};
use crate::controls::{AimIntent, ConfirmIntent, FireIntent, InputDevice, MovementIntent};
use crate::dungeon::{DungeonPlugin, FloorSeed, Room, SeedLabel};
use crate::enemies::EnemiesPlugin;
use crate::faith::Faith;
use crate::player::{Player, PlayerPlugin};
use crate::sprites::init_sprite_assets;

const SEED: u64 = 42;

/// Le jeu complet sans fenêtre : moine, combat, ennemis, donjon et run.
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
    .add_plugins(DungeonPlugin);
    start_in_run(&mut app);
    app.update();
    app
}

fn kill_the_monk(app: &mut App) {
    let world = app.world_mut();
    for mut health in world
        .query_filtered::<&mut Health, With<Player>>()
        .iter_mut(world)
    {
        health.take_damage(f32::MAX);
    }
    app.update();
    app.update();
}

fn confirm(app: &mut App) {
    app.insert_resource(ConfirmIntent(true));
    app.update();
    app.insert_resource(ConfirmIntent(false));
    app.update();
}

/// Rentre au monastère après la mort du moine, puis repart en run.
fn start_another_run(app: &mut App) {
    confirm(app);
    assert_eq!(run_state(app), RunState::Monastery);
    app.world_mut()
        .resource_mut::<NextState<RunState>>()
        .set(RunState::Playing);
    app.update();
}

fn run_state(app: &App) -> RunState {
    *app.world().resource::<State<RunState>>().get()
}

fn count<C: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query_filtered::<(), With<C>>().iter(world).count()
}

#[test]
fn the_monk_falling_freezes_the_game_and_shows_the_screen() {
    let mut app = test_app();

    kill_the_monk(&mut app);

    assert_eq!(run_state(&app), RunState::GameOver);
    assert!(app.world().resource::<Time<Virtual>>().is_paused());
    assert_eq!(count::<GameOverScreen>(&mut app), 1);
}

#[test]
fn the_screen_waits_for_the_monk_to_fall() {
    let mut app = test_app();
    kill_the_monk(&mut app);
    let is_shown = |app: &mut App| {
        let world = app.world_mut();
        world
            .query_filtered::<&Visibility, With<GameOverScreen>>()
            .iter(world)
            .all(|visibility| *visibility != Visibility::Hidden)
    };
    assert!(!is_shown(&mut app));

    for _ in 0..20 {
        app.update();
    }

    assert!(is_shown(&mut app));
}

#[test]
fn the_run_after_a_death_is_a_fresh_one() {
    let mut app = test_app();
    let rooms_before = count::<Room>(&mut app);
    kill_the_monk(&mut app);

    start_another_run(&mut app);

    assert_eq!(run_state(&app), RunState::Playing);
    assert!(!app.world().resource::<Time<Virtual>>().is_paused());
    assert_eq!(count::<GameOverScreen>(&mut app), 0);
    // Un seul moine, en pleine forme : l'ancien a disparu avec sa run.
    let world = app.world_mut();
    let monks: Vec<Health> = world
        .query_filtered::<&Health, With<Player>>()
        .iter(world)
        .copied()
        .collect();
    assert_eq!(monks.len(), 1);
    assert!((monks[0].fraction() - 1.0).abs() < 1e-6);
    // Un nouvel étage, sans les salles de l'ancien (sinon on en compterait
    // au moins 10).
    assert!((5..=8).contains(&rooms_before));
    let rooms_after = count::<Room>(&mut app);
    assert!((5..=8).contains(&rooms_after), "{rooms_after} salles");
}

#[test]
fn a_new_run_starts_without_faith() {
    let mut app = test_app();
    let faith = |app: &mut App| {
        let world = app.world_mut();
        let monks: Vec<u32> = world
            .query::<&Faith>()
            .iter(world)
            .map(Faith::current)
            .collect();
        monks
    };
    let world = app.world_mut();
    for mut reserve in world.query::<&mut Faith>().iter_mut(world) {
        reserve.gain(30);
    }
    assert_eq!(faith(&mut app), vec![30]);
    kill_the_monk(&mut app);

    start_another_run(&mut app);

    assert_eq!(faith(&mut app), vec![0]);
}

#[test]
fn confirming_does_nothing_during_the_run() {
    let mut app = test_app();
    confirm(&mut app);
    assert_eq!(run_state(&app), RunState::Playing);
    assert_eq!(count::<Player>(&mut app), 1);
}

#[test]
fn a_new_run_shows_its_own_seed() {
    let mut app = test_app();
    kill_the_monk(&mut app);

    start_another_run(&mut app);

    // Une graine tirée au hasard remplace celle du test, et l'écran
    // n'affiche qu'elle.
    let seed = app.world().resource::<FloorSeed>().0;
    let world = app.world_mut();
    let labels: Vec<String> = world
        .query_filtered::<&Text, With<SeedLabel>>()
        .iter(world)
        .map(|text| text.0.clone())
        .collect();
    assert_eq!(labels, vec![format!("Graine : {seed} - Difficulte : 0")]);
}

#[test]
fn the_end_screen_shows_the_key_of_the_last_device() {
    let mut app = test_app();
    kill_the_monk(&mut app);
    for (device, expected) in [
        (
            InputDevice::KeyboardMouse,
            "Espace pour rentrer au monastere",
        ),
        (InputDevice::Gamepad, "(A) pour rentrer au monastere"),
    ] {
        app.insert_resource(device);
        app.update();
        let world = app.world_mut();
        let hints: Vec<&str> = world
            .query_filtered::<&Text, With<ReturnHint>>()
            .iter(world)
            .map(|text| text.0.as_str())
            .collect();
        assert_eq!(hints, vec![expected]);
    }
}
