//! Le trajet de l'encensoir autour du moine (logique pure).
//!
//! Les coups suivent l'image : l'orbite dépend donc du côté où le moine est
//! dessiné. L'image montre un cercle vu de trois quarts, le jeu calcule sur
//! le cercle entier, vu du dessus.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

/// Sur la première image des animations, l'encensoir est un peu plus bas que
/// l'horizontale : de cet angle, en radians.
const START_BELOW: f32 = 0.4;

/// D'où part l'encensoir au début d'un tour, et dans quel sens il va.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Orbit {
    start_angle: f32,
    clockwise: bool,
}

impl Default for Orbit {
    fn default() -> Self {
        Self::seen_from(true, false)
    }
}

impl Orbit {
    /// L'orbite dessinée quand le moine est tourné à droite ou à gauche, de
    /// dos ou de face.
    pub(super) fn seen_from(right: bool, back: bool) -> Self {
        let starts_on_the_right = right != back;
        Self {
            start_angle: if starts_on_the_right {
                -START_BELOW
            } else {
                PI + START_BELOW
            },
            clockwise: right,
        }
    }

    /// Direction de l'encensoir (longueur 1) quand il a fait `turn` tour.
    pub(super) fn direction(self, turn: f32) -> Vec2 {
        let turned = if self.clockwise { -turn } else { turn } * TAU;
        Vec2::from_angle(self.start_angle + turned)
    }

    /// À quel moment du tour, de 0 à 1, l'encensoir passe dans la direction
    /// `offset`.
    pub(super) fn turn_towards(self, offset: Vec2) -> f32 {
        let turned = (offset.to_angle() - self.start_angle) / TAU;
        if self.clockwise { -turned } else { turned }.rem_euclid(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIDES: [(bool, bool); 4] = [(true, false), (false, false), (true, true), (false, true)];

    #[test]
    fn the_censer_comes_back_where_it_started() {
        for (right, back) in SIDES {
            let orbit = Orbit::seen_from(right, back);
            assert!(orbit.direction(0.0).distance(orbit.direction(1.0)) < 1e-4);
        }
    }

    #[test]
    fn it_meets_a_target_when_it_points_at_it() {
        for (right, back) in SIDES {
            let orbit = Orbit::seen_from(right, back);
            for turn in [0.1, 0.4, 0.9] {
                let found = orbit.turn_towards(orbit.direction(turn) * 50.0);
                assert!((found - turn).abs() < 1e-4, "{found} au lieu de {turn}");
            }
        }
    }

    #[test]
    fn it_follows_the_drawings() {
        // De face, tourné à droite : il part de la droite et passe devant.
        let front = Orbit::seen_from(true, false);
        assert!(front.direction(0.0).x > 0.9);
        assert!(front.direction(0.2).y < -0.9);
        // De dos, tourné à droite : il part de la gauche et passe derrière.
        let back = Orbit::seen_from(true, true);
        assert!(back.direction(0.0).x < -0.9);
        assert!(back.direction(0.3).y > 0.9);
        // Tourné à gauche, tout est inversé.
        let left = Orbit::seen_from(false, false);
        assert!(left.direction(0.0).x < -0.9);
        assert!(left.direction(0.2).y < -0.9);
    }
}
