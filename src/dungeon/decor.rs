//! Mobilier et torches des salles (logique pure).
//!
//! Tout est posé contre le mur du fond, là où personne ne marche : le décor
//! ne gêne jamais le combat. Il est tiré avec son propre générateur : le
//! changer ne change ni les salles ni les ennemis d'une graine.

use bevy::prelude::*;

use super::layout::{FloorLayout, RoomKind, RoomLayout, doors_of};
use super::rng::SeededRng;

/// Un meuble ou un vestige.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DecorKind {
    Altar,
    Bench,
    Bones,
    Candelabra,
    Font,
    Pillar,
    Statue,
    Tomb,
    Urn,
}

/// Un objet posé au sol : `base` est le milieu de son pied.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct DecorSpot {
    pub(super) kind: DecorKind,
    pub(super) base: Vec2,
}

/// Places du mobilier le long du mur du fond, en part de sa largeur.
const SLOTS: [f32; 4] = [0.12, 0.38, 0.62, 0.88];
/// Places des torches, entre les meubles.
const TORCH_SLOTS: [f32; 2] = [0.25, 0.75];
/// Distance entre le mur du fond et le pied des meubles, en pixels.
const WALL_GAP: f32 = 14.0;
/// Place à laisser libre de chaque côté du centre d'une porte, en pixels.
const DOOR_CLEARANCE: f32 = 110.0;
/// Une place sur ce nombre reste vide dans une salle de combat.
const EMPTY_ONE_IN: u32 = 4;
/// Mélangé à la graine de l'étage pour obtenir celle du décor.
const DECOR_SALT: u64 = 0x0DEC_0DEC;

/// Ce qu'on trouve dans une salle de combat à l'abandon.
const RUINS: [DecorKind; 6] = [
    DecorKind::Bones,
    DecorKind::Candelabra,
    DecorKind::Pillar,
    DecorKind::Statue,
    DecorKind::Tomb,
    DecorKind::Urn,
];
/// La salle de départ : une chapelle encore entretenue.
const CHAPEL: [DecorKind; 4] = [
    DecorKind::Candelabra,
    DecorKind::Bench,
    DecorKind::Font,
    DecorKind::Candelabra,
];
/// La salle du boss, de part et d'autre de l'autel.
const SANCTUARY: [DecorKind; 4] = [
    DecorKind::Statue,
    DecorKind::Candelabra,
    DecorKind::Candelabra,
    DecorKind::Statue,
];

/// Le mobilier de tout l'étage de la graine `seed`.
pub(super) fn plan_decor(layout: &FloorLayout, seed: u64) -> Vec<DecorSpot> {
    let mut rng = SeededRng::new(seed ^ DECOR_SALT);
    let mut spots = Vec::new();
    for (index, room) in layout.rooms.iter().enumerate() {
        let mut place = |kind: DecorKind, slot: f32| {
            if let Some(x) = free_place(layout, index, slot) {
                spots.push(DecorSpot {
                    kind,
                    base: Vec2::new(x, room.floor.max.y - WALL_GAP),
                });
            }
        };
        for (position, slot) in SLOTS.into_iter().enumerate() {
            match room.kind {
                RoomKind::Start => place(CHAPEL[position], slot),
                RoomKind::Boss => place(SANCTUARY[position], slot),
                RoomKind::Combat => {
                    let kind = RUINS[rng.index(RUINS.len())];
                    if rng.range(1, EMPTY_ONE_IN) > 1 {
                        place(kind, slot);
                    }
                }
            }
        }
        if room.kind == RoomKind::Boss {
            place(DecorKind::Altar, 0.5);
        }
    }
    spots
}

/// Abscisses des torches de la salle `room`, sur la face du mur du fond.
pub(super) fn torch_places(layout: &FloorLayout, room: usize) -> Vec<f32> {
    TORCH_SLOTS
        .into_iter()
        .filter_map(|slot| free_place(layout, room, slot))
        .collect()
}

/// L'abscisse de la place `slot` de la salle `room`, sauf si une porte
/// s'ouvre juste là.
fn free_place(layout: &FloorLayout, room: usize, slot: f32) -> Option<f32> {
    let RoomLayout { floor, .. } = layout.rooms.get(room)?;
    let x = floor.min.x + floor.width() * slot;
    let blocked = doors_of(&layout.corridors, room)
        .filter(|door| door.center().y > floor.max.y)
        .any(|door| (door.center().x - x).abs() < DOOR_CLEARANCE);
    (!blocked).then_some(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEEDS: std::ops::Range<u64> = 0..200;

    #[test]
    fn same_seed_gives_same_decor() {
        let layout = FloorLayout::generate(12);
        assert_eq!(plan_decor(&layout, 12), plan_decor(&layout, 12));
    }

    #[test]
    fn furniture_never_stands_in_a_doorway() {
        for seed in SEEDS {
            let layout = FloorLayout::generate(seed);
            for spot in plan_decor(&layout, seed) {
                for (_, door) in layout.corridors.iter().flat_map(|c| c.doors) {
                    assert!(
                        spot.base.distance(door.center()) > 60.0,
                        "graine {seed} : {spot:?} devant une porte"
                    );
                }
            }
        }
    }

    #[test]
    fn furniture_stands_inside_its_room() {
        for seed in SEEDS {
            let layout = FloorLayout::generate(seed);
            for spot in plan_decor(&layout, seed) {
                assert!(layout.rooms.iter().any(|r| r.floor.contains(spot.base)));
            }
        }
    }

    #[test]
    fn only_the_boss_room_has_an_altar() {
        for seed in SEEDS {
            let layout = FloorLayout::generate(seed);
            for spot in plan_decor(&layout, seed) {
                if spot.kind == DecorKind::Altar {
                    let room = layout.rooms.iter().find(|r| r.floor.contains(spot.base));
                    assert_eq!(room.map(|r| r.kind), Some(RoomKind::Boss));
                }
            }
        }
    }
}
