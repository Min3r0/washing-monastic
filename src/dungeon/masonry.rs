//! Les murs, découpés en morceaux à dessiner (logique pure).
//!
//! Vue 3/4 : on voit la face du mur du fond (en haut de l'écran), et
//! seulement le dessus des autres murs. Le mur du bas passe devant les
//! personnages. Les couloirs percent les murs des salles : ils sont dessinés
//! par-dessus, du sol au sommet de leurs propres murs.

use bevy::prelude::*;

use super::layout::{Corridor, WALL_THICKNESS};
use crate::sprites::FRONT_WALL_Z;

/// Hauteur de la face des murs du fond, en pixels.
pub(crate) const FACE_HEIGHT: f32 = 90.0;

/// Profondeurs d'affichage, du fond vers l'avant.
pub(super) const ROOM_FLOOR_Z: f32 = -3.0;
const ROOM_WALL_Z: f32 = -2.6;
pub(super) const CORRIDOR_FLOOR_Z: f32 = -2.4;
const CORRIDOR_WALL_Z: f32 = -2.3;
const CORRIDOR_CORNER_Z: f32 = -2.2;

/// Une sorte de pierre : chacune a son image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Block {
    /// La face d'un mur, vue de devant.
    Face,
    /// Le dessus d'un mur qui va de gauche à droite.
    HorizontalTop,
    /// Le dessus d'un mur qui va de bas en haut.
    VerticalTop,
    /// Le dessus d'un angle.
    Corner,
}

/// Un morceau de mur : l'image de `block` répétée sur tout `rect`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct MasonryPiece {
    pub(super) block: Block,
    pub(super) rect: Rect,
    pub(super) z: f32,
}

fn piece(block: Block, z: f32, min: Vec2, max: Vec2) -> MasonryPiece {
    MasonryPiece {
        block,
        rect: Rect::from_corners(min, max),
        z,
    }
}

/// Un angle : un carré de l'épaisseur des murs, posé au coin bas gauche `min`.
fn corner(z: f32, min: Vec2) -> MasonryPiece {
    piece(Block::Corner, z, min, min + Vec2::splat(WALL_THICKNESS))
}

/// Les murs autour du sol `floor` d'une salle, dont les portes sont `doors`.
pub(super) fn room_walls(floor: Rect, doors: &[Rect]) -> Vec<MasonryPiece> {
    let Rect { min, max } = floor;
    let thickness = WALL_THICKNESS;
    // Le dessus du mur du fond commence en haut de sa face.
    let top = max.y + FACE_HEIGHT;
    let mut pieces = vec![
        piece(
            Block::Face,
            ROOM_WALL_Z,
            Vec2::new(min.x, max.y),
            Vec2::new(max.x, top),
        ),
        piece(
            Block::HorizontalTop,
            ROOM_WALL_Z,
            Vec2::new(min.x, top),
            Vec2::new(max.x, top + thickness),
        ),
    ];
    for x in [min.x - thickness, max.x] {
        pieces.extend([
            piece(
                Block::VerticalTop,
                ROOM_WALL_Z,
                Vec2::new(x, min.y),
                Vec2::new(x + thickness, top),
            ),
            corner(ROOM_WALL_Z, Vec2::new(x, top)),
            corner(FRONT_WALL_Z, Vec2::new(x, min.y - thickness)),
        ]);
    }
    let openings = doors
        .iter()
        .filter(|door| door.center().y < min.y)
        .map(|door| (door.min.x, door.max.x))
        .collect();
    for (start, end) in solid_spans(min.x, max.x, openings) {
        pieces.push(piece(
            Block::HorizontalTop,
            FRONT_WALL_Z,
            Vec2::new(start, min.y - thickness),
            Vec2::new(end, min.y),
        ));
    }
    pieces
}

/// Les morceaux de mur qui restent entre `start` et `end` une fois les
/// ouvertures (début, fin) retirées.
fn solid_spans(start: f32, end: f32, mut openings: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    openings.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut spans = Vec::new();
    let mut from = start;
    for (opening_start, opening_end) in openings {
        spans.push((from, opening_start));
        from = opening_end;
    }
    spans.push((from, end));
    spans.retain(|(from, to)| to > from);
    spans
}

/// Les murs d'un couloir, avec un angle là où ils rejoignent ceux des salles.
pub(super) fn corridor_walls(corridor: &Corridor) -> Vec<MasonryPiece> {
    if corridor.horizontal {
        horizontal_corridor_walls(corridor.floor)
    } else {
        vertical_corridor_walls(corridor.floor)
    }
}

fn horizontal_corridor_walls(floor: Rect) -> Vec<MasonryPiece> {
    let Rect { min, max } = floor;
    let top = max.y + FACE_HEIGHT;
    let mut pieces = vec![piece(
        Block::Face,
        CORRIDOR_WALL_Z,
        Vec2::new(min.x, max.y),
        Vec2::new(max.x, top),
    )];
    for (y, wall_z, corner_z) in [
        (top, CORRIDOR_WALL_Z, CORRIDOR_CORNER_Z),
        (min.y - WALL_THICKNESS, FRONT_WALL_Z, FRONT_WALL_Z),
    ] {
        pieces.extend([
            piece(
                Block::HorizontalTop,
                wall_z,
                Vec2::new(min.x + WALL_THICKNESS, y),
                Vec2::new(max.x - WALL_THICKNESS, y + WALL_THICKNESS),
            ),
            corner(corner_z, Vec2::new(min.x, y)),
            corner(corner_z, Vec2::new(max.x - WALL_THICKNESS, y)),
        ]);
    }
    pieces
}

fn vertical_corridor_walls(floor: Rect) -> Vec<MasonryPiece> {
    let Rect { min, max } = floor;
    // En bas, le couloir perce le mur du fond d'une salle : ses murs partent
    // du sommet de ce mur. En haut, ils rejoignent le mur du bas de l'autre.
    let bottom = min.y + FACE_HEIGHT;
    let mut pieces = Vec::new();
    for x in [min.x - WALL_THICKNESS, max.x] {
        pieces.extend([
            piece(
                Block::VerticalTop,
                CORRIDOR_WALL_Z,
                Vec2::new(x, bottom + WALL_THICKNESS),
                Vec2::new(x + WALL_THICKNESS, max.y - WALL_THICKNESS),
            ),
            corner(CORRIDOR_CORNER_Z, Vec2::new(x, bottom)),
            corner(FRONT_WALL_Z, Vec2::new(x, max.y - WALL_THICKNESS)),
        ]);
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeon::layout::{FloorLayout, doors_of};

    const FLOOR: Rect = Rect {
        min: Vec2::new(-300.0, -200.0),
        max: Vec2::new(300.0, 200.0),
    };

    #[test]
    fn openings_split_a_wall() {
        assert_eq!(solid_spans(0.0, 100.0, vec![]), vec![(0.0, 100.0)]);
        assert_eq!(
            solid_spans(0.0, 100.0, vec![(60.0, 80.0), (20.0, 40.0)]),
            vec![(0.0, 20.0), (40.0, 60.0), (80.0, 100.0)]
        );
    }

    #[test]
    fn a_room_is_closed_on_every_side() {
        let walls = room_walls(FLOOR, &[]);
        for outside in [
            Vec2::new(0.0, 210.0),
            Vec2::new(0.0, -210.0),
            Vec2::new(310.0, 0.0),
            Vec2::new(-310.0, 0.0),
        ] {
            assert!(walls.iter().any(|wall| wall.rect.contains(outside)));
        }
        assert!(!walls.iter().any(|wall| wall.rect.contains(Vec2::ZERO)));
    }

    #[test]
    fn a_door_at_the_bottom_opens_the_front_wall() {
        let door = Rect::new(-60.0, -200.0 - WALL_THICKNESS, 60.0, -200.0);
        let walls = room_walls(FLOOR, &[door]);
        assert!(!walls.iter().any(|wall| wall.rect.contains(door.center())));
    }

    #[test]
    fn every_masonry_piece_has_a_size() {
        for seed in 0..100 {
            let layout = FloorLayout::generate(seed);
            let rooms = layout.rooms.iter().enumerate().flat_map(|(index, room)| {
                let doors: Vec<Rect> = doors_of(&layout.corridors, index).collect();
                room_walls(room.floor, &doors)
            });
            let corridors = layout.corridors.iter().flat_map(corridor_walls);
            for wall in rooms.chain(corridors) {
                let size = wall.rect.size();
                assert!(
                    size.min_element() >= WALL_THICKNESS,
                    "graine {seed} : {wall:?}"
                );
            }
        }
    }
}
