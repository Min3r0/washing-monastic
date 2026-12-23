//! Rencontres : quels ennemis apparaissent dans une salle, et où.
//!
//! La salle du boss n'accueille que lui, au centre.
//!
//! Décidées à la génération de l'étage, avec la même graine : un étage
//! partagé a aussi les mêmes ennemis aux mêmes endroits.

use bevy::prelude::*;

use super::layout::RoomKind;
use crate::enemies::EnemyKind;
use crate::obstacles::Obstacles;
use crate::rng::SeededRng;

/// Surface de sol par ennemi, en pixels carrés : plus la salle est grande,
/// plus elle est peuplée.
const FLOOR_AREA_PER_ENEMY: f32 = 110_000.0;
/// Nombre d'ennemis d'une salle de combat, quelle que soit sa taille.
const MIN_ENEMIES: u32 = 2;
const MAX_ENEMIES: u32 = 6;
/// Un ennemi sur ce nombre est un tireur, les autres sont des fonceurs.
const SHOOTER_ONE_IN: u32 = 3;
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

/// Les ennemis de la salle `floor`, placés loin des portes `doors` et hors des
/// `obstacles`.
pub(super) fn plan_encounter(
    rng: &mut SeededRng,
    kind: RoomKind,
    floor: Rect,
    doors: &[Vec2],
    obstacles: &Obstacles,
) -> Vec<EnemySpawn> {
    match kind {
        RoomKind::Start => Vec::new(),
        RoomKind::Combat => (0..enemy_count_for(floor))
            .map(|_| random_enemy(rng, floor, doors, obstacles))
            .collect(),
        // La salle du boss est grande : son centre est loin de toutes les portes.
        RoomKind::Boss => vec![EnemySpawn {
            kind: EnemyKind::Boss,
            position: floor.center(),
        }],
    }
}

/// Un ennemi au hasard, quelque part dans la salle `floor`.
pub(super) fn random_enemy(
    rng: &mut SeededRng,
    floor: Rect,
    doors: &[Vec2],
    obstacles: &Obstacles,
) -> EnemySpawn {
    EnemySpawn {
        kind: if rng.range(1, SHOOTER_ONE_IN) == 1 {
            EnemyKind::Shooter
        } else {
            EnemyKind::Charger
        },
        position: spawn_position(rng, floor, doors, obstacles),
    }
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

/// Une position au hasard dans la salle, loin des murs et si possible des portes.
fn spawn_position(rng: &mut SeededRng, floor: Rect, doors: &[Vec2], obstacles: &Obstacles) -> Vec2 {
    let area = floor.inflate(-WALL_MARGIN);
    for _ in 0..PLACEMENT_ATTEMPTS {
        let candidate = Vec2::new(
            rng.range_f32(area.min.x, area.max.x),
            rng.range_f32(area.min.y, area.max.y),
        );
        let is_free = obstacles.push_out(candidate, OBSTACLE_MARGIN) == candidate;
        if is_free
            && doors
                .iter()
                .all(|door| door.distance(candidate) >= DOOR_CLEARANCE)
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
            plan_encounter(&mut rng, RoomKind::Start, ROOM, &[], &Obstacles::default()).len(),
            0
        );
    }

    #[test]
    fn boss_room_holds_only_the_boss_in_its_center() {
        let mut rng = SeededRng::new(1);
        let spawns = plan_encounter(&mut rng, RoomKind::Boss, ROOM, &[], &Obstacles::default());
        assert_eq!(
            spawns,
            vec![EnemySpawn {
                kind: EnemyKind::Boss,
                position: ROOM.center(),
            }]
        );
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
                RoomKind::Combat,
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

    #[test]
    fn rooms_mix_chargers_and_shooters() {
        let mut rng = SeededRng::new(3);
        let kinds: Vec<EnemyKind> = (0..20)
            .flat_map(|_| {
                plan_encounter(&mut rng, RoomKind::Combat, ROOM, &[], &Obstacles::default())
            })
            .map(|spawn| spawn.kind)
            .collect();
        assert!(kinds.contains(&EnemyKind::Charger));
        assert!(kinds.contains(&EnemyKind::Shooter));
    }
}
