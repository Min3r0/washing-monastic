//! Logique pure de la minicarte : ce qui est révélé, et où le dessiner.
//!
//! Aucun système Bevy ici : tout se teste sans lancer le jeu.

use bevy::prelude::*;

use crate::dungeon::{Corridor, FloorLayout};

/// Ce que le moine sait d'une salle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RoomReveal {
    /// Jamais vue : absente de la minicarte.
    Hidden,
    /// Voisine d'une salle explorée : on en devine la forme.
    Glimpsed,
    /// Le moine y est entré : dessinée en entier, avec son état.
    Explored,
}

/// Ce que la minicarte montre de chaque salle de `floor`, d'après les salles
/// déjà explorées (`explored[index]` vrai si le moine est entré dans la salle).
pub(super) fn reveal_rooms(floor: &FloorLayout, explored: &[bool]) -> Vec<RoomReveal> {
    let is_explored = |index: usize| explored.get(index).copied().unwrap_or(false);
    let mut reveals: Vec<RoomReveal> = (0..floor.rooms.len())
        .map(|index| {
            if is_explored(index) {
                RoomReveal::Explored
            } else {
                RoomReveal::Hidden
            }
        })
        .collect();
    for corridor in &floor.corridors {
        let [(a, _), (b, _)] = corridor.doors;
        for (seen, other) in [(a, b), (b, a)] {
            if is_explored(seen)
                && let Some(reveal) = reveals.get_mut(other)
                && *reveal == RoomReveal::Hidden
            {
                *reveal = RoomReveal::Glimpsed;
            }
        }
    }
    reveals
}

/// Vrai si le couloir part d'une salle explorée : le moine a vu sa porte.
pub(super) fn corridor_revealed(corridor: &Corridor, explored: &[bool]) -> bool {
    corridor
        .doors
        .iter()
        .any(|&(room, _)| explored.get(room).copied().unwrap_or(false))
}

/// La salle dont le sol contient `position`, s'il y en a une (sinon le moine
/// est dans un couloir).
pub(super) fn room_at(floor: &FloorLayout, position: Vec2) -> Option<usize> {
    floor
        .rooms
        .iter()
        .position(|room| room.floor.contains(position))
}

/// Passage des coordonnées du monde (pixels, y vers le haut) à celles de la
/// minicarte (pixels d'écran depuis son coin haut gauche, y vers le bas).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct MinimapProjection {
    /// Coin haut gauche de l'étage, dans le monde.
    world_top_left: Vec2,
    /// Pixels de minicarte par pixel du monde.
    scale: f32,
    /// Décalage qui centre l'étage dans la minicarte.
    offset: Vec2,
}

impl MinimapProjection {
    /// Réduit tout l'étage pour qu'il tienne, centré, dans un cadre de
    /// taille `frame`, sans jamais dépasser l'échelle `max_scale`.
    pub(super) fn fit(floor: &FloorLayout, frame: Vec2, max_scale: f32) -> Self {
        let bounds = floor
            .rooms
            .iter()
            .map(|room| room.floor)
            .reduce(|all, room| all.union(room))
            .unwrap_or_default();
        let size = bounds.size().max(Vec2::ONE);
        let scale = (frame / size).min_element().min(max_scale);
        Self {
            world_top_left: Vec2::new(bounds.min.x, bounds.max.y),
            scale,
            offset: (frame - size * scale) / 2.0,
        }
    }

    /// Un point du monde sur la minicarte.
    pub(super) fn point(&self, world: Vec2) -> Vec2 {
        let from_top_left = Vec2::new(
            world.x - self.world_top_left.x,
            self.world_top_left.y - world.y,
        );
        from_top_left * self.scale + self.offset
    }

    /// Un rectangle du monde sur la minicarte.
    pub(super) fn rect(&self, world: Rect) -> Rect {
        Rect::from_corners(self.point(world.min), self.point(world.max))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEEDS: std::ops::Range<u64> = 0..200;
    const FRAME: Vec2 = Vec2::new(220.0, 160.0);
    const MAX_SCALE: f32 = 0.05;

    fn explored_only(floor: &FloorLayout, index: usize) -> Vec<bool> {
        (0..floor.rooms.len()).map(|i| i == index).collect()
    }

    #[test]
    fn nothing_explored_reveals_nothing() {
        let floor = FloorLayout::generate(7);
        let reveals = reveal_rooms(&floor, &[]);
        assert!(reveals.iter().all(|&r| r == RoomReveal::Hidden));
        assert!(
            floor
                .corridors
                .iter()
                .all(|corridor| !corridor_revealed(corridor, &[]))
        );
    }

    #[test]
    fn exploring_a_room_glimpses_exactly_its_neighbours() {
        for seed in SEEDS {
            let floor = FloorLayout::generate(seed);
            let explored = explored_only(&floor, 0);
            let reveals = reveal_rooms(&floor, &explored);
            assert_eq!(reveals[0], RoomReveal::Explored);
            for (index, reveal) in reveals.iter().enumerate().skip(1) {
                let neighbour = floor.corridors.iter().any(|corridor| {
                    let [(a, _), (b, _)] = corridor.doors;
                    (a, b) == (0, index) || (a, b) == (index, 0)
                });
                let expected = if neighbour {
                    RoomReveal::Glimpsed
                } else {
                    RoomReveal::Hidden
                };
                assert_eq!(*reveal, expected, "graine {seed}, salle {index}");
            }
        }
    }

    #[test]
    fn only_corridors_of_explored_rooms_are_revealed() {
        let floor = FloorLayout::generate(11);
        let explored = explored_only(&floor, 0);
        for corridor in &floor.corridors {
            let touches_start = corridor.doors.iter().any(|&(room, _)| room == 0);
            assert_eq!(corridor_revealed(corridor, &explored), touches_start);
        }
    }

    #[test]
    fn the_monk_starts_in_the_first_room() {
        let floor = FloorLayout::generate(3);
        assert_eq!(room_at(&floor, Vec2::ZERO), Some(0));
        assert_eq!(room_at(&floor, Vec2::splat(1.0e6)), None);
    }

    #[test]
    fn the_whole_floor_fits_inside_the_frame() {
        let frame = Rect::from_corners(Vec2::ZERO, FRAME);
        for seed in SEEDS {
            let floor = FloorLayout::generate(seed);
            let projection = MinimapProjection::fit(&floor, FRAME, MAX_SCALE);
            for room in &floor.rooms {
                let drawn = projection.rect(room.floor);
                assert!(frame.inflate(0.01).contains(drawn.min), "graine {seed}");
                assert!(frame.inflate(0.01).contains(drawn.max), "graine {seed}");
                assert!(drawn.width() > 1.0 && drawn.height() > 1.0);
            }
        }
    }

    #[test]
    fn north_is_up_on_the_minimap() {
        let floor = FloorLayout::generate(5);
        let projection = MinimapProjection::fit(&floor, FRAME, MAX_SCALE);
        let south = projection.point(Vec2::new(0.0, -100.0));
        let north = projection.point(Vec2::new(0.0, 100.0));
        assert!(north.y < south.y);
        let west = projection.point(Vec2::new(-100.0, 0.0));
        let east = projection.point(Vec2::new(100.0, 0.0));
        assert!(west.x < east.x);
    }
}
