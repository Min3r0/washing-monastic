//! Murs : le moine et les ennemis restent sur le sol, les projectiles
//! s'écrasent contre les murs, la patène ricoche dessus et le rayon de
//! l'ostensoir s'y arrête.
//!
//! Le sol praticable est une liste de rectangles (salles et couloirs). Une
//! entité qui en sort, par exemple en marchant dans un mur, est ramenée au
//! point praticable le plus proche : elle glisse le long du mur.

use bevy::prelude::*;

use super::layout::{Corridor, FloorLayout, WALL_THICKNESS};
use crate::combat::{Hitbox, MonstranceBeam, PATEN_RADIUS, Paten, Projectile};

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

    /// Le seul rectangle `floor`, entouré de murs.
    #[must_use]
    pub fn hall(floor: Rect) -> Self {
        Self { rects: vec![floor] }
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

    /// Vrai si un cercle de rayon `radius` posé en `point` tient entièrement
    /// sur le sol.
    fn fits(&self, point: Vec2, radius: f32) -> bool {
        self.nearest_standing_point(point, radius) == point
    }

    /// La longueur de sol devant `origin`, dans la `direction` donnée (de
    /// longueur 1), avant le premier mur.
    fn distance_to_wall(&self, origin: Vec2, direction: Vec2) -> f32 {
        let crossings: Vec<_> = self
            .rects
            .iter()
            .filter_map(|rect| crossing(*rect, origin, direction))
            .collect();
        // D'un rectangle à l'autre, tant qu'ils se touchent sur le trajet.
        let mut reach = 0.0;
        while let Some(&(_, exit)) = crossings
            .iter()
            .find(|(entry, exit)| *entry <= reach && *exit > reach)
        {
            reach = exit;
        }
        reach
    }

    /// La direction que prend un cercle après avoir ricoché, quand il allait
    /// de `from`, où il tient, vers `to`, où il ne tient plus.
    fn bounce(&self, direction: Vec2, from: Vec2, to: Vec2, radius: f32) -> Vec2 {
        let hits_side = !self.fits(Vec2::new(to.x, from.y), radius);
        let hits_top_or_bottom = !self.fits(Vec2::new(from.x, to.y), radius);
        match (hits_side, hits_top_or_bottom) {
            (true, false) => Vec2::new(-direction.x, direction.y),
            (false, true) => Vec2::new(direction.x, -direction.y),
            // Dans un coin, ou pile sur l'angle d'un mur : demi-tour.
            _ => -direction,
        }
    }
}

/// Les distances où la demi-droite partie de `origin` entre dans `rect` et en
/// sort, ou `None` si elle ne le traverse pas.
fn crossing(rect: Rect, origin: Vec2, direction: Vec2) -> Option<(f32, f32)> {
    let (mut entry, mut exit) = (0.0_f32, f32::INFINITY);
    for axis in 0..2 {
        let (from, step) = (origin[axis], direction[axis]);
        let (low, high) = (rect.min[axis], rect.max[axis]);
        if step == 0.0 {
            if from < low || from > high {
                return None;
            }
            continue;
        }
        let (a, b) = ((low - from) / step, (high - from) / step);
        entry = entry.max(a.min(b));
        exit = exit.min(a.max(b));
    }
    (entry < exit).then_some((entry, exit))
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

/// Arrête les rayons de l'ostensoir au premier mur.
pub(super) fn stop_beams_at_walls(
    area: Res<WalkableArea>,
    mut beams: Query<(&Transform, &mut MonstranceBeam)>,
) {
    for (transform, mut beam) in &mut beams {
        if let Some(direction) = beam.direction() {
            let origin = transform.translation.truncate();
            beam.block_at(area.distance_to_wall(origin, direction));
        }
    }
}

/// Fait ricocher sur les murs les patènes qui ne sont pas sur le retour.
pub(super) fn bounce_patens_off_walls(
    area: Res<WalkableArea>,
    mut patens: Query<(&mut Transform, &mut Paten)>,
) {
    for (mut transform, mut paten) in &mut patens {
        let position = transform.translation.truncate();
        if paten.is_returning() || area.fits(position, PATEN_RADIUS) {
            continue;
        }
        let previous = paten.previous_position();
        let from = area.nearest_standing_point(previous, PATEN_RADIUS);
        if from.distance(previous) > PATEN_RADIUS {
            // Les portes se sont fermées en la laissant dehors.
            paten.recall();
            continue;
        }
        let bounced = area.bounce(paten.direction(), from, position, PATEN_RADIUS);
        paten.ricochet(bounced);
        transform.translation = from.extend(transform.translation.z);
    }
}

#[cfg(test)]
mod tests;
