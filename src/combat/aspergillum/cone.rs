//! La zone arrosée par le goupillon (logique pure) : un cône devant le moine.

use std::f32::consts::PI;

use bevy::prelude::*;

use crate::combat::Hitbox;

/// Portée de l'eau depuis le centre du moine, en pixels : celle du dessin.
const CONE_REACH: f32 = 185.0;
/// Moitié de l'ouverture du cône, en radians (30 degrés).
const CONE_HALF_ANGLE: f32 = PI / 6.0;

/// Un cône d'eau qui part de `origin` vers `direction` (de longueur 1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Cone {
    pub(super) origin: Vec2,
    pub(super) direction: Vec2,
}

impl Cone {
    /// Vrai si l'eau atteint le cercle `hitbox` placé en `position`, même
    /// seulement par le bord.
    pub(super) fn reaches(self, position: Vec2, hitbox: Hitbox) -> bool {
        let offset = position - self.origin;
        let distance = offset.length();
        if distance <= hitbox.radius {
            return true;
        }
        // Vu du moine, un gros ennemi tout proche dépasse beaucoup sur les côtés.
        let half_width = (hitbox.radius / distance).asin();
        distance < CONE_REACH + hitbox.radius
            && self.direction.angle_to(offset).abs() < CONE_HALF_ANGLE + half_width
    }

    /// Direction (longueur 1) dans laquelle l'eau pousse ce qui est en `position`.
    pub(super) fn push_direction(self, position: Vec2) -> Vec2 {
        (position - self.origin).normalize_or(self.direction)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: Hitbox = Hitbox { radius: 18.0 };
    const CONE: Cone = Cone {
        origin: Vec2::new(50.0, 20.0),
        direction: Vec2::X,
    };

    fn reaches(angle_degrees: f32, distance: f32) -> bool {
        let offset = Vec2::from_angle(angle_degrees.to_radians()) * distance;
        CONE.reaches(CONE.origin + offset, BODY)
    }

    #[test]
    fn it_reaches_what_stands_in_front() {
        assert!(reaches(0.0, 60.0));
        assert!(reaches(25.0, 150.0));
        assert!(reaches(-25.0, 150.0));
    }

    #[test]
    fn it_misses_what_is_aside_behind_or_too_far() {
        assert!(!reaches(60.0, 150.0));
        assert!(!reaches(180.0, 60.0));
        assert!(!reaches(0.0, CONE_REACH + BODY.radius + 1.0));
    }

    #[test]
    fn touching_the_edge_is_enough() {
        assert!(reaches(0.0, CONE_REACH + BODY.radius - 1.0));
        assert!(reaches(35.0, 100.0));
    }

    #[test]
    fn it_works_across_the_half_turn() {
        // Vers la gauche, les angles passent de 180 à -180 degrés.
        let cone = Cone {
            origin: Vec2::ZERO,
            direction: Vec2::from_angle(175.0_f32.to_radians()),
        };
        let target = Vec2::from_angle((-170.0_f32).to_radians()) * 100.0;
        assert!(cone.reaches(target, BODY));
    }

    #[test]
    fn it_pushes_away_from_the_monk() {
        assert_eq!(CONE.push_direction(CONE.origin + Vec2::Y * 5.0), Vec2::Y);
        assert_eq!(CONE.push_direction(CONE.origin), CONE.direction);
    }
}
