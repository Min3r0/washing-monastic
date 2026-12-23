//! La zone touchée par un coup donné devant le moine (logique pure) : un cône,
//! ou un disque entier quand il s'ouvre tout autour de lui.

use bevy::prelude::*;

use super::Hitbox;

/// Un cône qui part de `origin` vers `direction` (de longueur 1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Cone {
    pub(super) origin: Vec2,
    pub(super) direction: Vec2,
    /// Portée depuis `origin`, en pixels.
    pub(super) reach: f32,
    /// Moitié de son ouverture, en radians : π pour frapper tout autour.
    pub(super) half_angle: f32,
}

impl Cone {
    /// Vrai s'il atteint le cercle `hitbox` placé en `position`, même
    /// seulement par le bord.
    pub(super) fn reaches(self, position: Vec2, hitbox: Hitbox) -> bool {
        let offset = position - self.origin;
        let distance = offset.length();
        if distance <= hitbox.radius {
            return true;
        }
        // Vu du moine, un gros ennemi tout proche dépasse beaucoup sur les côtés.
        let half_width = (hitbox.radius / distance).asin();
        distance < self.reach + hitbox.radius
            && self.direction.angle_to(offset).abs() < self.half_angle + half_width
    }

    /// Direction (longueur 1) dans laquelle le coup pousse ce qui est en `position`.
    pub(super) fn push_direction(self, position: Vec2) -> Vec2 {
        (position - self.origin).normalize_or(self.direction)
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use super::*;

    const BODY: Hitbox = Hitbox { radius: 18.0 };
    const CONE: Cone = Cone {
        origin: Vec2::new(50.0, 20.0),
        direction: Vec2::X,
        reach: 185.0,
        half_angle: PI / 6.0,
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
        assert!(!reaches(0.0, CONE.reach + BODY.radius + 1.0));
    }

    #[test]
    fn touching_the_edge_is_enough() {
        assert!(reaches(0.0, CONE.reach + BODY.radius - 1.0));
        assert!(reaches(35.0, 100.0));
    }

    #[test]
    fn it_works_across_the_half_turn() {
        // Vers la gauche, les angles passent de 180 à -180 degrés.
        let cone = Cone {
            origin: Vec2::ZERO,
            direction: Vec2::from_angle(175.0_f32.to_radians()),
            ..CONE
        };
        let target = Vec2::from_angle((-170.0_f32).to_radians()) * 100.0;
        assert!(cone.reaches(target, BODY));
    }

    #[test]
    fn wide_open_it_reaches_all_around() {
        let disc = Cone {
            half_angle: PI,
            ..CONE
        };
        for angle in [0.0_f32, 90.0, 180.0, 270.0] {
            let offset = Vec2::from_angle(angle.to_radians()) * 100.0;
            assert!(disc.reaches(disc.origin + offset, BODY));
        }
    }

    #[test]
    fn it_pushes_away_from_the_monk() {
        assert_eq!(CONE.push_direction(CONE.origin + Vec2::Y * 5.0), Vec2::Y);
        assert_eq!(CONE.push_direction(CONE.origin), CONE.direction);
    }
}
