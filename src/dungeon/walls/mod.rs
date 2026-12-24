//! Murs : le moine et les ennemis restent sur le sol, les projectiles
//! s'écrasent contre les murs, la patène ricoche dessus et le rayon de
//! l'ostensoir s'y arrête. Les obstacles posés dans les salles (voir
//! [`crate::obstacles`]) font comme les murs.
//!
//! Le sol praticable est une liste de rectangles (salles et couloirs). Une
//! entité qui en sort, par exemple en marchant dans un mur, est ramenée au
//! point praticable le plus proche : elle glisse le long du mur.

use bevy::prelude::*;

use super::boss_gate;
use super::layout::{Corridor, FloorLayout};
use crate::combat::{Hitbox, MonstranceBeam, PATEN_RADIUS, Paten, Projectile};
use crate::enemies::Hazard;
use crate::obstacles::{Flying, Obstacles, crossing};

/// Un couloir déborde de cette longueur dans chaque salle qu'il relie, pour
/// que le passage de la salle au couloir soit continu même pour un gros
/// personnage. Doit dépasser deux fois le plus grand rayon de [`Hitbox`].
const CORRIDOR_OVERLAP: f32 = 100.0;

/// Distance minimale entre un coup annoncé et un mur, en pixels : un peu plus
/// que le rayon du moine, qui ne va jamais plus près.
const HAZARD_MARGIN: f32 = 30.0;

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
}

/// La direction que prend un cercle après avoir ricoché, quand il allait de
/// `from`, où il tient, vers `to`, où il ne tient plus. `fits` dit s'il tient
/// en un point.
fn bounce(direction: Vec2, from: Vec2, to: Vec2, fits: impl Fn(Vec2) -> bool) -> Vec2 {
    let hits_side = !fits(Vec2::new(to.x, from.y));
    let hits_top_or_bottom = !fits(Vec2::new(from.x, to.y));
    match (hits_side, hits_top_or_bottom) {
        (true, false) => Vec2::new(-direction.x, direction.y),
        (false, true) => Vec2::new(direction.x, -direction.y),
        // Dans un coin, ou pile sur l'angle d'un mur : demi-tour.
        _ => -direction,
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
    let [low, high] = corridor.doors.map(|(room, _)| {
        if Some(room) == sealed {
            -boss_gate::depth_in_corridor(corridor, room)
        } else {
            CORRIDOR_OVERLAP
        }
    });
    Rect::from_corners(
        corridor.floor.min - axis * low,
        corridor.floor.max + axis * high,
    )
}

/// Ramène sur le sol, hors des obstacles, le moine et les ennemis. Ceux qui
/// volent passent au-dessus des obstacles, mais pas des murs.
pub(super) fn keep_bodies_on_floor(
    area: Res<WalkableArea>,
    obstacles: Res<Obstacles>,
    mut bodies: Query<(&mut Transform, &Hitbox, Has<Flying>), Without<Projectile>>,
) {
    for (mut transform, hitbox, is_flying) in &mut bodies {
        let position = transform.translation.truncate();
        // Un obstacle est toujours loin des murs : en sortir laisse sur le sol.
        let on_floor = area.nearest_standing_point(position, hitbox.radius);
        let allowed = if is_flying {
            on_floor
        } else {
            obstacles.push_out(on_floor, hitbox.radius)
        };
        // On ne touche au Transform que s'il faut : Bevy repère les changements.
        if allowed != position {
            transform.translation = allowed.extend(transform.translation.z);
        }
    }
}

/// Arrête les projectiles qui sortent du sol (ils ont touché un mur) ou qui
/// heurtent un obstacle haut.
pub(super) fn stop_projectiles_at_walls(
    area: Res<WalkableArea>,
    obstacles: Res<Obstacles>,
    mut projectiles: Query<(&Transform, &mut Projectile)>,
) {
    for (transform, mut projectile) in &mut projectiles {
        let position = transform.translation.truncate();
        if !area.contains(position) || obstacles.stops_shot(position, 0.0) {
            projectile.spend();
        }
    }
}

/// Annule les coups annoncés dans un mur, ou si près que leur cercle y serait
/// dessiné. Passe après l'arrivée des coups : on ne les voit jamais.
pub(super) fn remove_hazards_in_walls(
    mut commands: Commands,
    area: Res<WalkableArea>,
    hazards: Query<(Entity, &Transform), Added<Hazard>>,
) {
    for (entity, transform) in &hazards {
        if !area.fits(transform.translation.truncate(), HAZARD_MARGIN) {
            commands.entity(entity).despawn();
        }
    }
}

/// Arrête les rayons de l'ostensoir au premier mur ou obstacle haut.
pub(super) fn stop_beams_at_walls(
    area: Res<WalkableArea>,
    obstacles: Res<Obstacles>,
    mut beams: Query<(&Transform, &mut MonstranceBeam)>,
) {
    for (transform, mut beam) in &mut beams {
        if let Some(direction) = beam.direction() {
            let origin = transform.translation.truncate();
            beam.block_at(area.distance_to_wall(origin, direction));
            beam.block_at(obstacles.distance_to_cover(origin, direction));
        }
    }
}

/// Fait ricocher sur les murs et les obstacles hauts les patènes qui ne sont
/// pas sur le retour.
pub(super) fn bounce_patens_off_walls(
    area: Res<WalkableArea>,
    obstacles: Res<Obstacles>,
    mut patens: Query<(&mut Transform, &mut Paten)>,
) {
    let fits =
        |point: Vec2| area.fits(point, PATEN_RADIUS) && !obstacles.stops_shot(point, PATEN_RADIUS);
    for (mut transform, mut paten) in &mut patens {
        let position = transform.translation.truncate();
        if paten.is_returning() || fits(position) {
            continue;
        }
        let previous = paten.previous_position();
        let from = area.nearest_standing_point(previous, PATEN_RADIUS);
        if from.distance(previous) > PATEN_RADIUS {
            // Les portes se sont fermées en la laissant dehors.
            paten.recall();
            continue;
        }
        let bounced = bounce(paten.direction(), from, position, fits);
        paten.ricochet(bounced);
        transform.translation = from.extend(transform.translation.z);
    }
}

#[cfg(test)]
mod tests;
