use std::time::Duration;

use bevy::ecs::system::RunSystemOnce;
use bevy::time::TimeUpdateStrategy;

use super::*;
use crate::combat::{Blast, ContactDamage, Stunned, Team};
use crate::penances::Penance;
use crate::sprites::init_sprite_assets;

fn test_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    init_sprite_assets(&mut app);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        100,
    )))
    .add_plugins(EnemiesPlugin);
    app.update();
    app
}

fn spawn_one_of_each(mut commands: Commands, assets: EnemyAssets) {
    for kind in [
        EnemyKind::Charger,
        EnemyKind::Shooter,
        EnemyKind::Imp,
        EnemyKind::Crusader,
        EnemyKind::Gargoyle,
        EnemyKind::Gravedigger,
        EnemyKind::WillOWisp,
        EnemyKind::WhiteLady,
        EnemyKind::Boss(BossKind::Prior),
    ] {
        assets.spawn(&mut commands, kind, Vec2::ZERO);
    }
}

#[test]
fn spawns_the_requested_enemies() {
    let mut app = test_app();
    app.world_mut()
        .run_system_once(spawn_one_of_each)
        .expect("l'apparence des ennemis est prête dès le départ");

    let world = app.world_mut();
    assert_eq!(world.query::<&Enemy>().iter(world).count(), 9);
    assert_eq!(world.query::<&charger::Charger>().iter(world).count(), 1);
    assert_eq!(world.query::<&shooter::Shooter>().iter(world).count(), 1);
    assert_eq!(world.query::<&Boss>().iter(world).count(), 1);
}

fn total_health(app: &mut App) -> f32 {
    let world = app.world_mut();
    let mut enemies = world.query_filtered::<&Health, With<Enemy>>();
    enemies.iter(world).map(Health::max).sum()
}

#[test]
fn endurance_toughens_enemies_once() {
    let mut penances = Penances::default();
    penances.light(Penance::Endurance);
    let mut app = test_app();
    app.insert_resource(penances);
    app.world_mut()
        .run_system_once(spawn_one_of_each)
        .expect("l'apparence des ennemis est prête dès le départ");
    let usual = total_health(&mut app);

    app.update();
    app.update();

    let expected = usual * penances.enemy_health_factor();
    assert!((total_health(&mut app) - expected).abs() < 1e-3);
}

#[test]
fn enemies_wait_until_they_are_out_of_the_ground() {
    let mut app = test_app();
    app.world_mut()
        .run_system_once(spawn_one_of_each)
        .expect("l'apparence des ennemis est prête dès le départ");
    let count_emerging = |app: &mut App| {
        let world = app.world_mut();
        world.query::<&Emerging>().iter(world).count()
    };
    assert_eq!(count_emerging(&mut app), 9);

    for _ in 0..20 {
        app.update();
    }

    assert_eq!(count_emerging(&mut app), 0);
}

/// App avec un moine en (0, 0), sans obstacle, et l'ennemi `kind` à droite de
/// lui, déjà sorti de terre. Le temps avance de 0,05 s à chaque image.
fn duel_against(kind: EnemyKind) -> (App, Entity) {
    let mut app = test_app();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        50,
    )));
    app.world_mut().spawn((Player, Transform::default()));
    app.world_mut()
        .run_system_once(move |mut commands: Commands, assets: EnemyAssets| {
            assets.spawn(&mut commands, kind, Vec2::X * 200.0);
        })
        .expect("l'apparence des ennemis est prête dès le départ");
    let world = app.world_mut();
    let enemy = world
        .query_filtered::<Entity, With<Enemy>>()
        .single(world)
        .expect("un seul ennemi vient d'apparaître");
    app.world_mut().entity_mut(enemy).remove::<Emerging>();
    (app, enemy)
}

fn run_for(app: &mut App, seconds: f32) {
    let mut left = seconds;
    while left > 0.0 {
        app.update();
        left -= 0.05;
    }
}

fn count<T: Component>(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&T>().iter(world).count()
}

/// Fait avancer le jeu jusqu'à ce que `happened` soit vrai, 10 s au plus.
fn wait_until(app: &mut App, happened: impl Fn(&mut App) -> bool) -> bool {
    (0..200).any(|_| {
        app.update();
        happened(app)
    })
}

#[test]
fn a_gravedigger_raises_a_few_worthless_ghouls() {
    let (mut app, digger) = duel_against(EnemyKind::Gravedigger);
    run_for(&mut app, 15.0);
    assert_eq!(count::<Charger>(&mut app), 2, "deux goules debout au plus");

    // On les abat à mesure : il finit par ne plus avoir de tombes à ouvrir.
    let mut raised = 0;
    for _ in 0..10 {
        let world = app.world_mut();
        let ghouls: Vec<Entity> = world
            .query_filtered::<Entity, With<Charger>>()
            .iter(world)
            .collect();
        raised += ghouls.len();
        for ghoul in ghouls {
            assert!(app.world().get::<crate::coins::CoinReward>(ghoul).is_none());
            app.world_mut().despawn(ghoul);
        }
        run_for(&mut app, 5.0);
    }
    assert_eq!(raised, 4);
    assert!(app.world().get::<ContactDamage>(digger).is_some());
}

#[test]
fn a_will_o_wisp_explodes_near_the_monk() {
    let (mut app, wisp) = duel_against(EnemyKind::WillOWisp);
    assert!(wait_until(&mut app, |app| count::<Blast>(app) == 1));
    assert!(app.world().get_entity(wisp).is_err(), "il a disparu");
}

#[test]
fn a_stunned_will_o_wisp_calms_down() {
    let (mut app, wisp) = duel_against(EnemyKind::WillOWisp);
    assert!(wait_until(&mut app, |app| {
        count::<body::DangerRing>(app) == 1
    }));
    app.world_mut()
        .entity_mut(wisp)
        .insert(Stunned::lasting(60.0));
    run_for(&mut app, 3.0);
    assert_eq!(count::<body::DangerRing>(&mut app), 0);
    assert_eq!(count::<Blast>(&mut app), 0);
}

#[test]
fn a_white_lady_cannot_be_touched_while_she_is_gone() {
    let (mut app, lady) = duel_against(EnemyKind::WhiteLady);
    let is_gone = |app: &mut App| app.world().get::<Team>(lady).is_none();
    assert!(wait_until(&mut app, is_gone));
    assert_eq!(
        app.world().get::<Visibility>(lady),
        Some(&Visibility::Hidden)
    );
    // Elle revient de l'autre côté du moine, puis crie.
    assert!(wait_until(&mut app, |app| !is_gone(app)));
    let x = app
        .world()
        .get::<Transform>(lady)
        .map_or(f32::NAN, |transform| transform.translation.x);
    assert!(x < 0.0, "{x}");
    assert!(wait_until(&mut app, |app| count::<Blast>(app) == 1));
}

#[test]
fn a_gargoyle_leaps_on_the_monk() {
    let (mut app, gargoyle) = duel_against(EnemyKind::Gargoyle);
    let is_flying = |app: &mut App| app.world().get::<Team>(gargoyle).is_none();
    assert!(wait_until(&mut app, is_flying));
    assert!(wait_until(&mut app, |app| count::<Blast>(app) == 1));
    assert!(!is_flying(&mut app), "au sol, on peut la frapper");
    let position = app
        .world()
        .get::<Transform>(gargoyle)
        .map_or(Vec2::NAN, |transform| transform.translation.truncate());
    assert!(position.length() < 1.0, "{position}");
}

#[test]
fn a_crusader_loses_his_shield_then_raises_it_again() {
    let (mut app, crusader) = duel_against(EnemyKind::Crusader);
    let hit = |app: &mut App| {
        if let Some(mut health) = app.world_mut().get_mut::<Health>(crusader) {
            health.take_damage(1.0);
        }
        app.update();
    };
    let state = |app: &App| {
        app.world()
            .get::<Health>(crusader)
            .map(|health| (health.shield(), health.fraction() < 1.0))
    };
    app.update();
    assert_eq!(state(&app), Some((2, false)));

    hit(&mut app);
    hit(&mut app);
    assert_eq!(state(&app), Some((0, false)), "le bouclier a tout arrêté");
    hit(&mut app);
    assert_eq!(state(&app), Some((0, true)));

    run_for(&mut app, 3.0);
    assert_eq!(state(&app), Some((0, true)), "pas encore");
    run_for(&mut app, 1.5);
    assert_eq!(state(&app), Some((2, true)));
}

#[test]
fn imps_strike_then_run_away() {
    let (mut app, imp) = duel_against(EnemyKind::Imp);
    let distance = |app: &App| {
        app.world()
            .get::<Transform>(imp)
            .map_or(f32::NAN, |transform| {
                transform.translation.truncate().length()
            })
    };
    assert!(wait_until(&mut app, |app| distance(app) < 40.0));
    assert!(wait_until(&mut app, |app| distance(app) > 150.0));
    assert!(wait_until(&mut app, |app| distance(app) < 40.0));
}
