//! Tests des prières : prix, effets, et refus des prières inutiles.

use std::time::Duration;

use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::combat::{CombatPlugin, ContactDamage, HitRecovery, Hitbox, Team};
use crate::controls::{AimIntent, FireIntent};
use crate::enemies::Enemy;
use crate::faith::{FaithPlugin, FaithReward, FaithWisp};
use crate::sprites::init_sprite_assets;

const FRAME: Duration = Duration::from_millis(100);
const FULL_FAITH: u32 = 100;
const ENEMY_HEALTH: f32 = 10.0;

/// Le combat et les prières, avec un moine en (0, 0) qui a `faith` points de foi.
fn test_app(prayers: [Prayer; 2], faith: u32) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    init_sprite_assets(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME))
        .init_resource::<PrayerIntent>()
        .init_resource::<AimIntent>()
        .init_resource::<FireIntent>()
        .add_plugins((CombatPlugin, FaithPlugin, PrayersPlugin));
    app.insert_resource(EquippedPrayers(prayers));
    let mut purse = Faith::new(FULL_FAITH);
    purse.gain(faith);
    let monk = app
        .world_mut()
        .spawn((
            Player,
            Team::Monk,
            Hitbox { radius: 20.0 },
            Health::new(6.0),
            HitRecovery::new(1.0),
            purse,
            Transform::default(),
        ))
        .id();
    app.update();
    (app, monk)
}

/// Récite la prière de la première case, puis relâche la touche.
fn recite(app: &mut App) {
    app.world_mut().resource_mut::<PrayerIntent>().recite[0] = true;
    app.update();
    app.world_mut().resource_mut::<PrayerIntent>().recite[0] = false;
}

fn spawn_enemy(app: &mut App, position: Vec2) -> Entity {
    app.world_mut()
        .spawn((
            Enemy,
            Team::Enemies,
            Hitbox { radius: 18.0 },
            Health::new(ENEMY_HEALTH),
            Transform::from_translation(position.extend(0.0)),
        ))
        .id()
}

fn hurt(app: &mut App, entity: Entity, damage: f32) {
    if let Some(mut health) = app.world_mut().get_mut::<Health>(entity) {
        health.take_damage(damage);
    }
}

fn health_of(app: &App, entity: Entity) -> f32 {
    app.world()
        .get::<Health>(entity)
        .map_or(f32::NAN, Health::current)
}

fn faith_of(app: &App, monk: Entity) -> u32 {
    app.world().get::<Faith>(monk).map_or(0, Faith::current)
}

fn count<C: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&C>().iter(world).count()
}

#[test]
fn healing_costs_faith_and_gives_health_back() {
    let (mut app, monk) = test_app([Prayer::Healing, Prayer::Blessing], FULL_FAITH);
    hurt(&mut app, monk, 3.0);
    recite(&mut app);
    assert!((health_of(&app, monk) - 5.0).abs() < 1e-6);
    assert_eq!(faith_of(&app, monk), FULL_FAITH - Prayer::Healing.cost());
}

#[test]
fn without_enough_faith_nothing_happens() {
    let too_little = Prayer::Healing.cost() - 1;
    let (mut app, monk) = test_app([Prayer::Healing, Prayer::Blessing], too_little);
    hurt(&mut app, monk, 3.0);
    recite(&mut app);
    assert!((health_of(&app, monk) - 3.0).abs() < 1e-6);
    assert_eq!(faith_of(&app, monk), too_little);
}

#[test]
fn useless_prayers_cost_nothing() {
    for prayer in [Prayer::Healing, Prayer::Exorcism] {
        let (mut app, monk) = test_app([prayer, Prayer::Blessing], FULL_FAITH);
        // Trop loin pour l'exorcisme.
        spawn_enemy(&mut app, Vec2::new(900.0, 0.0));
        recite(&mut app);
        assert_eq!(faith_of(&app, monk), FULL_FAITH, "{prayer:?}");
    }
}

#[test]
fn a_running_prayer_is_not_paid_twice() {
    for prayer in [Prayer::Blessing, Prayer::Protection] {
        let (mut app, monk) = test_app([prayer, Prayer::Healing], FULL_FAITH);
        recite(&mut app);
        recite(&mut app);
        assert_eq!(
            faith_of(&app, monk),
            FULL_FAITH - prayer.cost(),
            "{prayer:?}"
        );
    }
}

#[test]
fn a_dead_monk_does_not_pray() {
    let (mut app, monk) = test_app([Prayer::Healing, Prayer::Blessing], FULL_FAITH);
    app.world_mut()
        .entity_mut(monk)
        .insert(crate::combat::KeepWhenDead);
    hurt(&mut app, monk, 6.0);
    recite(&mut app);
    assert!(health_of(&app, monk).abs() < 1e-6);
    assert_eq!(faith_of(&app, monk), FULL_FAITH);
}

#[test]
fn a_blessing_strengthens_every_hit_then_fades() {
    let (mut app, _) = test_app([Prayer::Blessing, Prayer::Healing], FULL_FAITH);
    let enemy = spawn_enemy(&mut app, Vec2::new(500.0, 0.0));
    recite(&mut app);
    app.update();
    assert_eq!(count::<blessing::BlessingHalo>(&mut app), 1);
    hurt(&mut app, enemy, 2.0);
    assert!((health_of(&app, enemy) - (ENEMY_HEALTH - 3.0)).abs() < 1e-6);

    for _ in 0..110 {
        app.update();
    }

    assert_eq!(count::<Blessing>(&mut app), 0);
    assert_eq!(count::<blessing::BlessingHalo>(&mut app), 0);
    hurt(&mut app, enemy, 2.0);
    assert!((health_of(&app, enemy) - (ENEMY_HEALTH - 5.0)).abs() < 1e-6);
}

#[test]
fn a_blessing_does_not_look_like_a_wound() {
    let (mut app, _) = test_app([Prayer::Blessing, Prayer::Healing], FULL_FAITH);
    let enemy = spawn_enemy(&mut app, Vec2::new(500.0, 0.0));
    app.update();
    app.world_mut().clear_trackers();
    recite(&mut app);
    app.update();
    let changed = app
        .world()
        .entity(enemy)
        .get_ref::<Health>()
        .is_some_and(|health| health.last_changed() == health.added());
    assert!(changed, "la vie de l'ennemi n'a pas été signalée changée");
}

#[test]
fn protection_stops_two_hits_then_bursts() {
    let (mut app, monk) = test_app([Prayer::Protection, Prayer::Healing], FULL_FAITH);
    recite(&mut app);
    app.update();
    assert_eq!(count::<protection::ShieldBubble>(&mut app), 1);

    // Un ennemi collé au moine : un coup par seconde, à cause du répit.
    let enemy = spawn_enemy(&mut app, Vec2::new(30.0, 0.0));
    app.world_mut()
        .entity_mut(enemy)
        .insert(ContactDamage { damage: 1.0 });
    for _ in 0..15 {
        app.update();
    }
    assert!((health_of(&app, monk) - 6.0).abs() < 1e-6);
    assert_eq!(count::<protection::ShieldBubble>(&mut app), 0);

    for _ in 0..10 {
        app.update();
    }
    assert!((health_of(&app, monk) - 5.0).abs() < 1e-6);
}

#[test]
fn exorcism_hurts_only_the_enemies_nearby() {
    let (mut app, _) = test_app([Prayer::Exorcism, Prayer::Healing], FULL_FAITH);
    let near = spawn_enemy(&mut app, Vec2::new(150.0, 0.0));
    let also_near = spawn_enemy(&mut app, Vec2::new(0.0, -200.0));
    let far = spawn_enemy(&mut app, Vec2::new(300.0, 0.0));
    recite(&mut app);
    assert!(health_of(&app, near) < ENEMY_HEALTH);
    assert!(health_of(&app, also_near) < ENEMY_HEALTH);
    assert!((health_of(&app, far) - ENEMY_HEALTH).abs() < 1e-6);
}

#[test]
fn enemies_slain_by_exorcism_still_give_faith() {
    let (mut app, _) = test_app([Prayer::Exorcism, Prayer::Healing], FULL_FAITH);
    let enemy = spawn_enemy(&mut app, Vec2::new(200.0, 0.0));
    app.world_mut()
        .entity_mut(enemy)
        .insert((Health::new(1.0), FaithReward(10)));
    recite(&mut app);
    app.update();
    assert!(app.world().get_entity(enemy).is_err(), "l'ennemi est tombé");
    assert_eq!(count::<FaithWisp>(&mut app), 1);
}

#[test]
fn icons_turn_grey_when_faith_runs_out() {
    let (mut app, _) = test_app([Prayer::Blessing, Prayer::Healing], FULL_FAITH);
    let shown = |app: &mut App| {
        let world = app.world_mut();
        let icons: Vec<_> = world
            .query::<&display::SlotIcon>()
            .iter(world)
            .filter_map(|icon| icon.shown)
            .collect();
        icons
    };
    let icons = shown(&mut app);
    assert!(icons.contains(&(Prayer::Blessing, true)));
    assert!(icons.contains(&(Prayer::Healing, true)));

    recite(&mut app); // Il reste 60 : juste de quoi se soigner.
    assert!(shown(&mut app).contains(&(Prayer::Healing, true)));
    app.world_mut()
        .resource_mut::<EquippedPrayers>()
        .equip(0, Prayer::Protection);
    recite(&mut app);
    assert!(shown(&mut app).contains(&(Prayer::Healing, false)));
}

#[test]
fn the_slots_show_the_keys_of_the_last_device() {
    let (mut app, _) = test_app([Prayer::Blessing, Prayer::Healing], 0);
    for (device, expected) in [
        (InputDevice::Gamepad, ["LB", "RB"]),
        (InputDevice::KeyboardMouse, ["A", "E"]),
    ] {
        app.insert_resource(device);
        app.update();
        let world = app.world_mut();
        let keys: Vec<&str> = world
            .query_filtered::<&Text, With<display::SlotKey>>()
            .iter(world)
            .map(|text| text.0.as_str())
            .collect();
        assert_eq!(keys, expected);
    }
}
