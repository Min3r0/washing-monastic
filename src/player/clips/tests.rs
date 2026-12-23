//! Tests des animations du moine.

use super::*;
use crate::combat::{
    CENSER_TURN_SECONDS, MISSAL_LOWER_SECONDS, MISSAL_PARRY_SECONDS, MISSAL_RAISE_SECONDS,
    MONSTRANCE_LOWER_SECONDS, MONSTRANCE_RAISE_SECONDS,
};
use crate::sprites::init_sprite_assets;

fn monk_clips() -> MonkClips {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    init_sprite_assets(&mut app);
    MonkClips::from_world(app.world_mut())
}

#[test]
fn the_drawn_censer_turns_as_fast_as_the_real_one() {
    let clips = monk_clips();
    let censer = clips.with(EquippedWeapon::Censer);
    for attack in [&censer.attack.still, &censer.attack.walking] {
        for clip in [&attack.front, &attack.back] {
            assert!((clip.duration() - CENSER_TURN_SECONDS).abs() < 1e-4);
        }
    }
}

#[test]
fn the_monstrance_is_drawn_raised_when_it_shines() {
    let clips = monk_clips();
    let monstrance = clips.with(EquippedWeapon::Monstrance);
    for walking in [false, true] {
        for (pose, seconds) in [
            (Pose::Raising { walking }, MONSTRANCE_RAISE_SECONDS),
            (Pose::Lowering { walking }, MONSTRANCE_LOWER_SECONDS),
        ] {
            let clip = monstrance.for_look(MonkLook { pose, ..default() });
            assert!((clip.duration() - seconds).abs() < 1e-4);
        }
    }
}

#[test]
fn the_missal_is_drawn_as_fast_as_it_protects() {
    let clips = monk_clips();
    let missal = clips.with(EquippedWeapon::Missal);
    for walking in [false, true] {
        for (pose, seconds) in [
            (Pose::Raising { walking }, MISSAL_RAISE_SECONDS),
            (Pose::Parrying { walking }, MISSAL_PARRY_SECONDS),
            (Pose::Lowering { walking }, MISSAL_LOWER_SECONDS),
        ] {
            let clip = missal.for_look(MonkLook { pose, ..default() });
            assert!((clip.duration() - seconds).abs() < 1e-4);
        }
    }
}

#[test]
fn heavy_weapons_have_a_drawing_for_each_blow() {
    let clips = monk_clips();
    let crosier = clips.with(EquippedWeapon::Crosier);
    for walking in [false, true] {
        let clip = |pose| crosier.for_look(MonkLook { pose, ..default() });
        let quick = clip(Pose::Attacking { walking });
        let charged = clip(Pose::Charging { walking });
        assert!(!quick.is_same(charged));
    }
}

#[test]
fn hands_are_empty_only_while_the_paten_flies() {
    let clips = monk_clips();
    let armed = MonkLook {
        pose: Pose::Idle,
        ..default()
    };
    let empty_handed = MonkLook {
        empty_handed: true,
        ..armed
    };
    let paten = clips.with(EquippedWeapon::Paten);
    let is_same = |a: &Clip, b: &Clip| a.is_same(b);
    assert!(!is_same(
        paten.for_look(armed),
        paten.for_look(empty_handed)
    ));
    let hosts = clips.with(EquippedWeapon::Hosts);
    assert!(is_same(hosts.for_look(armed), hosts.for_look(empty_handed)));
}
