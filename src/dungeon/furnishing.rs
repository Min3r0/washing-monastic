//! Ce qui se dresse au milieu de certaines salles (logique pure) : des
//! colonnes, des bancs ou une statue, rangés selon quelques dispositions.
//!
//! Une disposition est décrite en part de la taille de la salle : elle
//! s'étire avec elle, et laisse toujours la place de circuler.

use bevy::prelude::*;

use crate::obstacles::{Obstacle, Obstacles};
use crate::rng::SeededRng;

/// Deux salles de combat sur ce nombre ont des obstacles.
const FURNISHED_TWO_IN: u32 = 3;
/// Hauteur de sol à partir de laquelle une nef a trois rangées de bancs, en pixels.
const THREE_ROWS_HEIGHT: f32 = 600.0;
/// Hauteur du centre d'un corps au-dessus de ses pieds, en pixels : un
/// obstacle est dessiné d'autant plus bas que la place qu'il occupe.
const BODY_HEIGHT: f32 = 45.0;

/// Une sorte d'obstacle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObstacleKind {
    /// Haute : elle arrête les tirs.
    Column,
    /// Haute, elle aussi, et plus large.
    Statue,
    /// Bas : les tirs passent au-dessus.
    Bench,
}

impl ObstacleKind {
    /// Place occupée au sol, en pixels.
    fn footprint(self) -> Vec2 {
        match self {
            Self::Column => Vec2::new(56.0, 36.0),
            Self::Statue => Vec2::new(76.0, 44.0),
            Self::Bench => Vec2::new(128.0, 28.0),
        }
    }

    fn is_tall(self) -> bool {
        self != Self::Bench
    }
}

/// Un obstacle prévu dans une salle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObstacleSpot {
    /// Sa sorte, qui décide de son image et de sa hauteur.
    pub kind: ObstacleKind,
    /// Le centre de la place qu'il occupe, à la hauteur du centre des corps.
    pub center: Vec2,
}

impl ObstacleSpot {
    /// La place qu'il occupe vraiment.
    #[must_use]
    pub fn obstacle(self) -> Obstacle {
        Obstacle {
            solid: Rect::from_center_size(self.center, self.kind.footprint()),
            is_tall: self.kind.is_tall(),
        }
    }

    /// Le milieu de la place qu'il occupe sur les dalles.
    pub(super) fn ground_center(self) -> Vec2 {
        self.center - Vec2::new(0.0, BODY_HEIGHT)
    }

    /// Le milieu du bord bas de son dessin.
    pub(super) fn base(self) -> Vec2 {
        self.ground_center() - Vec2::new(0.0, self.kind.footprint().y / 2.0)
    }
}

/// La géométrie de plusieurs obstacles.
pub(super) fn solids<'a>(spots: impl IntoIterator<Item = &'a ObstacleSpot>) -> Obstacles {
    Obstacles(spots.into_iter().map(|spot| spot.obstacle()).collect())
}

/// Une façon de meubler le milieu d'une salle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Arrangement {
    /// Quatre colonnes en carré.
    Colonnade,
    /// Deux files de bancs de part et d'autre d'une allée.
    Nave,
    /// Une statue au centre, entre deux colonnes en diagonale.
    Shrine,
}

const ARRANGEMENTS: [Arrangement; 3] = [
    Arrangement::Colonnade,
    Arrangement::Nave,
    Arrangement::Shrine,
];

/// Tire au sort la disposition d'une salle de combat, ou `None` si son
/// milieu reste vide.
pub(super) fn draw_arrangement(rng: &mut SeededRng) -> Option<Arrangement> {
    let is_furnished = rng.range(1, FURNISHED_TWO_IN) <= 2;
    let arrangement = ARRANGEMENTS[rng.index(ARRANGEMENTS.len())];
    is_furnished.then_some(arrangement)
}

impl Arrangement {
    /// Les obstacles de cette disposition dans la salle `floor`.
    pub(super) fn place_in(self, floor: Rect) -> Vec<ObstacleSpot> {
        self.places(floor.height())
            .into_iter()
            .map(|(kind, x, y)| ObstacleSpot {
                kind,
                center: floor.center() + Vec2::new(x, y) * floor.size(),
            })
            .collect()
    }

    /// Chaque obstacle et sa position depuis le centre, en part de la taille
    /// de la salle, qui fait `height` pixels de haut.
    fn places(self, height: f32) -> Vec<(ObstacleKind, f32, f32)> {
        use ObstacleKind::{Bench, Column, Statue};
        match self {
            Self::Colonnade => vec![
                (Column, -0.24, 0.23),
                (Column, 0.24, 0.23),
                (Column, -0.24, -0.23),
                (Column, 0.24, -0.23),
            ],
            Self::Nave => {
                let rows: &[f32] = if height < THREE_ROWS_HEIGHT {
                    &[0.17, -0.17]
                } else {
                    &[0.24, 0.0, -0.24]
                };
                rows.iter()
                    .flat_map(|&y| [(Bench, -0.2, y), (Bench, 0.2, y)])
                    .collect()
            }
            Self::Shrine => vec![
                (Statue, 0.0, 0.0),
                (Column, -0.27, 0.2),
                (Column, 0.27, -0.2),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::layout::{FloorLayout, RoomKind, doors_of};

    const SEEDS: std::ops::Range<u64> = 0..300;
    /// De quoi laisser passer deux personnages de front (rayon 20).
    const MIN_PASSAGE: f32 = 80.0;
    /// Le moine ne se cogne pas dès l'entrée.
    const DOOR_CLEARANCE: f32 = 110.0;

    #[test]
    fn some_combat_rooms_have_obstacles_and_no_other_room() {
        let (mut furnished, mut empty) = (0, 0);
        for seed in SEEDS {
            for room in FloorLayout::generate(seed).rooms {
                match (room.kind, room.obstacles.is_empty()) {
                    (RoomKind::Combat, false) => furnished += 1,
                    (RoomKind::Combat, true) => empty += 1,
                    (_, is_empty) => assert!(is_empty, "graine {seed}"),
                }
            }
        }
        assert!(furnished > empty);
        assert!(empty > 0);
    }

    #[test]
    fn there_is_always_room_to_walk_around_obstacles() {
        for seed in SEEDS {
            for room in FloorLayout::generate(seed).rooms {
                let walkable = room.floor.inflate(-MIN_PASSAGE);
                for (index, spot) in room.obstacles.iter().enumerate() {
                    let solid = spot.obstacle().solid;
                    assert_eq!(walkable.intersect(solid), solid, "graine {seed} : {spot:?}");
                    for other in &room.obstacles[index + 1..] {
                        let around = solid.inflate(MIN_PASSAGE);
                        assert!(around.intersect(other.obstacle().solid).is_empty());
                    }
                }
            }
        }
    }

    #[test]
    fn obstacles_never_block_a_door() {
        for seed in SEEDS {
            let floor = FloorLayout::generate(seed);
            for (index, room) in floor.rooms.iter().enumerate() {
                for door in doors_of(&floor.corridors, index) {
                    for spot in &room.obstacles {
                        let solid = spot.obstacle().solid;
                        let nearest = solid.clamp_point(door.center());
                        assert!(nearest.distance(door.center()) > DOOR_CLEARANCE);
                    }
                }
            }
        }
    }
}
