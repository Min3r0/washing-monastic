use std::time::Duration;

use bevy::ecs::system::RunSystemOnce;
use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::combat::{Blast, Projectile, Team};
use crate::enemies::EnemiesPlugin;
use crate::player::Player;
use crate::sprites::init_sprite_assets;

/// App avec un moine en (0, 0) et le boss `kind` à droite de lui. Le temps
/// avance de 0,05 s à chaque image.
fn duel_against(kind: BossKind) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    init_sprite_assets(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        50,
    )))
    .add_plugins(EnemiesPlugin);
    app.update();
    app.world_mut().spawn((Player, Transform::default()));
    app.world_mut()
        .run_system_once(move |mut commands: Commands, assets: BossAssets| {
            assets.spawn(&mut commands, kind, Vec2::X * 300.0);
        })
        .expect("l'apparence des boss est prête dès le départ");
    let world = app.world_mut();
    let boss = world
        .query_filtered::<Entity, With<Boss>>()
        .single(world)
        .expect("un seul boss vient d'apparaître");
    (app, boss)
}

/// Fait avancer le jeu jusqu'à ce que `happened` soit vrai, 20 s au plus.
fn wait_until(app: &mut App, happened: impl Fn(&mut App) -> bool) -> bool {
    (0..400).any(|_| {
        app.update();
        happened(app)
    })
}

fn count<T: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&T>().iter(world).count()
}

/// Le plus grand nombre de `T` présents en même temps pendant 15 s.
fn most_at_once<T: Component>(app: &mut App) -> usize {
    (0..300)
        .map(|_| {
            app.update();
            count::<T>(app)
        })
        .max()
        .unwrap_or(0)
}

/// Retire au boss un peu plus de la moitié de sa vie.
fn halve_health(app: &mut App, boss: Entity) {
    let mut health = app
        .world_mut()
        .get_mut::<Health>(boss)
        .expect("le boss est en vie");
    let amount = health.max() * 0.6;
    health.take_damage(amount);
}

#[test]
fn every_boss_has_its_own_name() {
    let names = BossKind::ALL.map(|kind| {
        let (app, boss) = duel_against(kind);
        app.world().get::<Boss>(boss).map(|boss| boss.name)
    });
    assert!(names.iter().all(Option::is_some));
    assert!(names[0] != names[1] && names[1] != names[2] && names[0] != names[2]);
}

#[test]
fn the_colossus_slams_then_marks_the_ground() {
    let (mut app, _) = duel_against(BossKind::Colossus);
    assert!(wait_until(&mut app, |app| count::<Blast>(app) == 1));
    assert_eq!(count::<Hazard>(&mut app), 0, "la frappe vient en premier");
    assert!(wait_until(&mut app, |app| count::<Hazard>(app) > 0));
    assert!(wait_until(&mut app, |app| count::<Hazard>(app) == 0));
}

#[test]
fn hazards_vanish_with_the_boss() {
    let (mut app, boss) = duel_against(BossKind::Colossus);
    assert!(wait_until(&mut app, |app| count::<Hazard>(app) > 0));
    app.world_mut().despawn(boss);
    app.update();
    app.update();
    assert_eq!(count::<Hazard>(&mut app), 0);
}

#[test]
fn an_enraged_colossus_throws_bones() {
    let (mut app, boss) = duel_against(BossKind::Colossus);
    assert_eq!(most_at_once::<Projectile>(&mut app), 0);
    halve_health(&mut app, boss);
    assert!(most_at_once::<Projectile>(&mut app) > 0);
}

#[test]
fn the_abbess_cannot_be_touched_while_she_is_gone() {
    let (mut app, abbess) = duel_against(BossKind::Abbess);
    let is_gone = |app: &mut App| app.world().get::<Team>(abbess).is_none();
    let x = |app: &App| {
        app.world()
            .get::<Transform>(abbess)
            .map_or(f32::NAN, |transform| transform.translation.x)
    };
    let is_hidden = |app: &App| app.world().get::<Visibility>(abbess) == Some(&Visibility::Hidden);
    assert!(wait_until(&mut app, is_gone));
    assert!(is_hidden(&app));
    assert!(x(&app) < 0.0, "elle revient de l'autre côté du moine");
    assert!(wait_until(&mut app, |app| !is_gone(app)));
    assert!(!is_hidden(&app));
}

#[test]
fn crows_wait_then_dive_on_the_monk() {
    let (mut app, _) = duel_against(BossKind::Abbess);
    let waiting = |app: &mut App| {
        let world = app.world_mut();
        world
            .query::<&Projectile>()
            .iter(world)
            .filter(|shot| shot.velocity == Vec2::ZERO)
            .count()
    };
    assert!(wait_until(&mut app, |app| waiting(app) == 3));
    assert!(wait_until(&mut app, |app| waiting(app) == 0));
}

#[test]
fn an_enraged_abbess_shoots_more_feathers() {
    let (mut app, abbess) = duel_against(BossKind::Abbess);
    let calm = most_at_once::<Projectile>(&mut app);
    halve_health(&mut app, abbess);
    assert!(most_at_once::<Projectile>(&mut app) > calm);
}
