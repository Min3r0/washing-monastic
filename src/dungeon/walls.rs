//! Murs : le moine et les ennemis restent sur le sol, les projectiles
//! s'écrasent contre les murs.
//!
//! Le sol praticable est une liste de rectangles (salles et couloirs). Une
//! entité qui en sort, par exemple en marchant dans un mur, est ramenée au
//! point praticable le plus proche : elle glisse le long du mur.

use bevy::prelude::*;

use super::layout::{Corridor, FloorLayout, WALL_THICKNESS};
use crate::combat::{Hitbox, Projectile};

/// Un couloir déborde de cette longueur dans chaque salle qu'il relie, pour
/// que le passage de la salle au couloir soit continu même pour un gros
/// personnage. Doit dépasser deux fois le plus grand rayon de [`Hitbox`].
const CORRIDOR_OVERLAP: f32 = 100.0;

/// Le sol où l'on peut se tenir en ce moment.
///
/// Toutes les salles et tous les couloirs quand les portes sont ouvertes,
/// seulement la salle en cours pendant un combat, et tout sauf la salle du
/// boss tant qu'elle est scellée.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct WalkableArea {
    rects: Vec<Rect>,
}

impl WalkableArea {
    /// Tout l'étage : salles et couloirs.
    #[must_use]
    pub fn whole_floor(layout: &FloorLayout) -> Self {
        Self::with_sealed_room(layout, None)
    }

    /// Tout l'étage sauf la salle `room` : ses couloirs s'arrêtent devant ses portes.
    #[must_use]
    pub fn floor_without_room(layout: &FloorLayout, room: usize) -> Self {
        Self::with_sealed_room(layout, Some(room))
    }

    fn with_sealed_room(layout: &FloorLayout, sealed: Option<usize>) -> Self {
        let rooms = layout
            .rooms
            .iter()
            .enumerate()
            .filter(|&(index, _)| Some(index) != sealed)
            .map(|(_, room)| room.floor);
        let corridors = layout
            .corridors
            .iter()
            .map(|corridor| corridor_passage(corridor, sealed));
        Self {
            rects: rooms.chain(corridors).collect(),
        }
    }

    /// Une seule salle, portes fermées.
    #[must_use]
    pub fn single_room(layout: &FloorLayout, room: usize) -> Self {
        Self {
            rects: layout
                .rooms
                .get(room)
                .map(|r| r.floor)
                .into_iter()
                .collect(),
        }
    }

    /// Vrai si `point` est sur le sol praticable.
    #[must_use]
    pub fn contains(&self, point: Vec2) -> bool {
        self.rects.iter().any(|rect| rect.contains(point))
    }

    /// Le point le plus proche de `point` où un cercle de rayon `radius`
    /// tient entièrement sur le sol. Renvoie `point` s'il y tient déjà.
    #[must_use]
    pub fn nearest_standing_point(&self, point: Vec2, radius: f32) -> Vec2 {
        self.rects
            .iter()
            .map(|rect| rect.inflate(-radius))
            .filter(|rect| !rect.is_empty())
            .map(|rect| rect.clamp_point(point))
            .min_by(|a, b| {
                a.distance_squared(point)
                    .total_cmp(&b.distance_squared(point))
            })
            .unwrap_or(point)
    }
}

/// Le sol praticable d'un couloir : il déborde dans les salles ouvertes et
/// s'arrête devant la porte de la salle `sealed`.
fn corridor_passage(corridor: &Corridor, sealed: Option<usize>) -> Rect {
    let axis = if corridor.horizontal {
        Vec2::X
    } else {
        Vec2::Y
    };
    let extension = |room: usize| {
        if Some(room) == sealed {
            -WALL_THICKNESS
        } else {
            CORRIDOR_OVERLAP
        }
    };
    let [(low, _), (high, _)] = corridor.doors;
    Rect::from_corners(
        corridor.floor.min - axis * extension(low),
        corridor.floor.max + axis * extension(high),
    )
}

/// Ramène sur le sol le moine et les ennemis.
pub(super) fn keep_bodies_on_floor(
    area: Res<WalkableArea>,
    mut bodies: Query<(&mut Transform, &Hitbox), Without<Projectile>>,
) {
    for (mut transform, hitbox) in &mut bodies {
        let position = transform.translation.truncate();
        let allowed = area.nearest_standing_point(position, hitbox.radius);
        // On ne touche au Transform que s'il faut : Bevy repère les changements.
        if allowed != position {
            transform.translation = allowed.extend(transform.translation.z);
        }
    }
}

/// Arrête les projectiles qui sortent du sol (ils ont touché un mur).
pub(super) fn stop_projectiles_at_walls(
    area: Res<WalkableArea>,
    mut projectiles: Query<(&Transform, &mut Projectile)>,
) {
    for (transform, mut projectile) in &mut projectiles {
        if !area.contains(transform.translation.truncate()) {
            projectile.spend();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_rooms_and_a_corridor() -> WalkableArea {
        WalkableArea {
            rects: vec![
                Rect::new(-500.0, -300.0, -100.0, 300.0),
                Rect::new(100.0, -300.0, 500.0, 300.0),
                // Couloir horizontal de x = -100 à 100, débordant dans les salles.
                Rect::new(-180.0, -60.0, 180.0, 60.0),
            ],
        }
    }

    #[test]
    fn a_body_on_the_floor_stays_put() {
        let area = two_rooms_and_a_corridor();
        let point = Vec2::new(-300.0, 100.0);
        assert_eq!(area.nearest_standing_point(point, 20.0), point);
    }

    #[test]
    fn a_body_in_a_wall_slides_along_it() {
        let area = two_rooms_and_a_corridor();
        let pushed = area.nearest_standing_point(Vec2::new(-300.0, 295.0), 20.0);
        assert_eq!(pushed, Vec2::new(-300.0, 280.0));
    }

    #[test]
    fn a_body_can_walk_through_the_corridor() {
        let area = two_rooms_and_a_corridor();
        // Pas à pas d'une salle à l'autre, en restant au milieu du couloir.
        let mut position = Vec2::new(-300.0, 0.0);
        while position.x < 300.0 {
            let next = position + Vec2::new(5.0, 0.0);
            position = area.nearest_standing_point(next, 20.0);
            assert_eq!(position, next, "bloqué en {position}");
        }
    }

    #[test]
    fn projectiles_stop_outside_the_floor() {
        let area = two_rooms_and_a_corridor();
        assert!(area.contains(Vec2::new(0.0, 0.0)));
        assert!(!area.contains(Vec2::new(0.0, 200.0)));
    }

    #[test]
    fn a_closed_room_has_no_way_out() {
        let layout = FloorLayout::generate(5);
        let room = WalkableArea::single_room(&layout, 0);
        for corridor in &layout.corridors {
            assert!(!room.contains(corridor.floor.center()));
        }
        let whole = WalkableArea::whole_floor(&layout);
        for corridor in &layout.corridors {
            assert!(whole.contains(corridor.floor.center()));
        }
    }

    #[test]
    fn a_sealed_room_blocks_only_its_own_doors() {
        // Plusieurs graines : la salle du boss est tour à tour de chaque côté.
        for seed in 0..50 {
            let layout = FloorLayout::generate(seed);
            for sealed in 0..layout.rooms.len() {
                let area = WalkableArea::floor_without_room(&layout, sealed);
                assert!(!area.contains(layout.rooms[sealed].floor.center()));
                for corridor in &layout.corridors {
                    assert!(area.contains(corridor.floor.center()));
                    for (room, door) in corridor.doors {
                        assert_eq!(
                            area.contains(door.center()),
                            room != sealed,
                            "graine {seed}, salle {sealed} scellée, porte de {room}"
                        );
                    }
                }
            }
        }
    }
}
