//! Rencontres : quels ennemis apparaissent dans une salle, et où.
//!
//! La salle du boss n'accueille que lui, au centre : l'un des [`BossKind`].
//!
//! Décidées à la génération de l'étage, avec la même graine : un étage
//! partagé a aussi les mêmes ennemis aux mêmes endroits.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::layout::RoomKind;
use crate::enemies::{BossKind, EnemyKind};
use crate::obstacles::Obstacles;
use crate::rng::SeededRng;

/// Surface de sol par ennemi, en pixels carrés : plus la salle est grande,
/// plus elle est peuplée.
const FLOOR_AREA_PER_ENEMY: f32 = 110_000.0;
/// Nombre d'ennemis d'une salle de combat, quelle que soit sa taille.
const MIN_ENEMIES: u32 = 2;
const MAX_ENEMIES: u32 = 6;
/// Les ennemis des salles de combat. Plus un type est cité, plus il est fréquent.
const COMMON_KINDS: [EnemyKind; 13] = [
    EnemyKind::Charger,
    EnemyKind::Charger,
    EnemyKind::Charger,
    EnemyKind::Shooter,
    EnemyKind::Shooter,
    EnemyKind::Imp,
    EnemyKind::Imp,
    EnemyKind::WillOWisp,
    EnemyKind::WillOWisp,
    EnemyKind::Crusader,
    EnemyKind::Gargoyle,
    EnemyKind::Gravedigger,
    EnemyKind::WhiteLady,
];
/// Les diablotins viennent en bande : leur nombre, et la distance entre
/// chacun et le milieu de la bande, en pixels.
const IMP_PACK_SIZE: u16 = 3;
const IMP_PACK_RADIUS: f32 = 34.0;
/// Pour que le boss ait sa propre suite de nombres au hasard.
const BOSS_SALT: u64 = 0x626F_7373;
/// Distance minimale entre un ennemi et les murs, en pixels.
const WALL_MARGIN: f32 = 60.0;
/// Distance minimale entre un ennemi et un obstacle, en pixels.
const OBSTACLE_MARGIN: f32 = 30.0;
/// Distance minimale entre un ennemi et une porte, pour ne pas tomber sur
/// le moine dès qu'il entre.
const DOOR_CLEARANCE: f32 = 260.0;
/// Essais pour trouver une place loin des portes avant d'abandonner.
const PLACEMENT_ATTEMPTS: u32 = 30;

/// Un ennemi prévu dans une salle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnemySpawn {
    /// Type d'ennemi.
    pub kind: EnemyKind,
    /// Position d'apparition, en pixels (coordonnées du monde).
    pub position: Vec2,
}

/// Les ennemis de la salle `floor`, où attend `boss` si c'est la sienne, placés loin des portes `doors` et hors des
/// `obstacles`.
pub(super) fn plan_encounter(
    rng: &mut SeededRng,
    (kind, boss): (RoomKind, BossKind),
    floor: Rect,
    doors: &[Vec2],
    obstacles: &Obstacles,
) -> Vec<EnemySpawn> {
    match kind {
        RoomKind::Start => Vec::new(),
        RoomKind::Combat => {
            let mut encounter = Vec::new();
            for _ in 0..enemy_count_for(floor) {
                add_random_enemy(&mut encounter, rng, floor, doors, obstacles);
            }
            encounter
        }
        // La salle du boss est grande : son centre est loin de toutes les portes.
        RoomKind::Boss => vec![EnemySpawn {
            kind: EnemyKind::Boss(boss),
            position: floor.center(),
        }],
    }
}

/// Le boss de l'étage de graine `seed`.
///
/// Tiré avec son propre générateur : les autres salles d'une graine ne
/// dépendent pas du nombre de boss.
pub(super) fn draw_boss(seed: u64) -> BossKind {
    let mut rng = SeededRng::new(seed ^ BOSS_SALT);
    BossKind::ALL[rng.index(BossKind::ALL.len())]
}

/// Ajoute à `encounter` un ennemi au hasard, quelque part dans la salle
/// `floor`. Une bande de diablotins compte pour un seul ennemi.
pub(super) fn add_random_enemy(
    encounter: &mut Vec<EnemySpawn>,
    rng: &mut SeededRng,
    floor: Rect,
    doors: &[Vec2],
    obstacles: &Obstacles,
) {
    let mut kind = COMMON_KINDS[rng.index(COMMON_KINDS.len())];
    if comes_alone(kind) && encounter.iter().any(|spawn| spawn.kind == kind) {
        kind = EnemyKind::Charger;
    }
    let spread = match kind {
        EnemyKind::Imp => IMP_PACK_RADIUS,
        _ => 0.0,
    };
    let center = spawn_position(rng, floor, doors, obstacles, spread);
    if kind != EnemyKind::Imp {
        encounter.push(EnemySpawn {
            kind,
            position: center,
        });
        return;
    }
    encounter.extend((0..IMP_PACK_SIZE).map(|index| {
        let angle = TAU * f32::from(index) / f32::from(IMP_PACK_SIZE);
        let position = center + Vec2::from_angle(angle) * IMP_PACK_RADIUS;
        EnemySpawn {
            kind,
            position: obstacles.push_out(position, OBSTACLE_MARGIN),
        }
    }));
}

/// Vrai pour les ennemis qu'on ne trouve jamais à deux dans une salle : à
/// plusieurs, ils ne laisseraient aucun répit.
fn comes_alone(kind: EnemyKind) -> bool {
    matches!(
        kind,
        EnemyKind::Crusader
            | EnemyKind::Gargoyle
            | EnemyKind::Gravedigger
            | EnemyKind::WhiteLady
            | EnemyKind::Boss(_)
    )
}

/// Nombre d'ennemis d'une salle de combat selon sa surface.
fn enemy_count_for(floor: Rect) -> u32 {
    let count = (floor.area() / FLOOR_AREA_PER_ENEMY).round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "le nombre est borné juste après, et une surface n'est jamais négative"
    )]
    let count = count as u32;
    count.clamp(MIN_ENEMIES, MAX_ENEMIES)
}

/// Une position au hasard dans la salle, loin des murs et si possible des
/// portes, pour un groupe qui s'étend à `spread` pixels autour d'elle.
fn spawn_position(
    rng: &mut SeededRng,
    floor: Rect,
    doors: &[Vec2],
    obstacles: &Obstacles,
    spread: f32,
) -> Vec2 {
    let area = floor.inflate(-WALL_MARGIN - spread);
    for _ in 0..PLACEMENT_ATTEMPTS {
        let candidate = Vec2::new(
            rng.range_f32(area.min.x, area.max.x),
            rng.range_f32(area.min.y, area.max.y),
        );
        let is_free = obstacles.push_out(candidate, OBSTACLE_MARGIN + spread) == candidate;
        if is_free
            && doors
                .iter()
                .all(|door| door.distance(candidate) >= DOOR_CLEARANCE + spread)
        {
            return candidate;
        }
    }
    // Petite salle pleine de portes : le centre reste le plus loin de toutes.
    obstacles.push_out(floor.center(), OBSTACLE_MARGIN)
}

#[cfg(test)]
mod tests {
    use super::super::furnishing::solids;
    use super::super::layout::FloorLayout;
    use super::*;

    const ROOM: Rect = Rect {
        min: Vec2::new(-400.0, -300.0),
        max: Vec2::new(400.0, 300.0),
    };

    #[test]
    fn enemies_never_appear_in_an_obstacle() {
        for seed in 0..300 {
            for room in FloorLayout::generate(seed).rooms {
                let obstacles = solids(&room.obstacles);
                for spawn in room.encounter {
                    let free = obstacles.push_out(spawn.position, OBSTACLE_MARGIN);
                    assert_eq!(free, spawn.position, "graine {seed}");
                }
            }
        }
    }

    #[test]
    fn start_room_is_empty() {
        let mut rng = SeededRng::new(1);
        assert_eq!(
            plan_encounter(
                &mut rng,
                (RoomKind::Start, BossKind::Prior),
                ROOM,
                &[],
                &Obstacles::default()
            )
            .len(),
            0
        );
    }

    #[test]
    fn boss_room_holds_only_the_boss_in_its_center() {
        let mut rng = SeededRng::new(1);
        let spawns = plan_encounter(
            &mut rng,
            (RoomKind::Boss, BossKind::Abbess),
            ROOM,
            &[],
            &Obstacles::default(),
        );
        assert_eq!(
            spawns,
            vec![EnemySpawn {
                kind: EnemyKind::Boss(BossKind::Abbess),
                position: ROOM.center(),
            }]
        );
    }

    #[test]
    fn every_boss_shows_up_about_as_often() {
        for boss in BossKind::ALL {
            let count = (0..300).filter(|&seed| draw_boss(seed) == boss).count();
            assert!((70..=130).contains(&count), "{boss:?} : {count}");
        }
    }

    #[test]
    fn bigger_rooms_have_more_enemies() {
        let small = Rect::from_center_size(Vec2::ZERO, Vec2::new(560.0, 400.0));
        let big = Rect::from_center_size(Vec2::ZERO, Vec2::new(1040.0, 760.0));
        assert_eq!(enemy_count_for(small), MIN_ENEMIES);
        assert!(enemy_count_for(big) > enemy_count_for(small));
        assert!(enemy_count_for(big) <= MAX_ENEMIES);
    }

    #[test]
    fn enemies_appear_inside_the_room_away_from_doors() {
        let doors = [Vec2::new(-400.0, 0.0), Vec2::new(0.0, 300.0)];
        for seed in 0..50 {
            let mut rng = SeededRng::new(seed);
            for spawn in plan_encounter(
                &mut rng,
                (RoomKind::Combat, BossKind::Prior),
                ROOM,
                &doors,
                &Obstacles::default(),
            ) {
                assert!(ROOM.inflate(-WALL_MARGIN).contains(spawn.position));
                for door in doors {
                    assert!(door.distance(spawn.position) >= DOOR_CLEARANCE);
                }
            }
        }
    }

    /// Les ennemis de 200 salles tirées au hasard.
    fn many_encounters() -> Vec<Vec<EnemySpawn>> {
        let mut rng = SeededRng::new(3);
        let nothing = Obstacles::default();
        (0..200)
            .map(|_| {
                plan_encounter(
                    &mut rng,
                    (RoomKind::Combat, BossKind::Prior),
                    ROOM,
                    &[],
                    &nothing,
                )
            })
            .collect()
    }

    #[test]
    fn every_kind_shows_up_sooner_or_later() {
        let encounters = many_encounters();
        for kind in COMMON_KINDS {
            let is_met = encounters.iter().flatten().any(|spawn| spawn.kind == kind);
            assert!(is_met, "{kind:?}");
        }
    }

    #[test]
    fn imps_come_in_packs_and_the_fiercest_come_alone() {
        for encounter in many_encounters() {
            let count = |kind| encounter.iter().filter(|spawn| spawn.kind == kind).count();
            assert_eq!(count(EnemyKind::Imp) % usize::from(IMP_PACK_SIZE), 0);
            for kind in COMMON_KINDS.into_iter().filter(|kind| comes_alone(*kind)) {
                assert!(count(kind) <= 1, "{kind:?}");
            }
        }
    }
}
