//! Déplacements communs à plusieurs ennemis : avancer sans traverser les
//! obstacles, s'arrêter au contact, garder ses distances.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::{Emerging, Enemy, player_position};
use crate::combat::Incensed;
use crate::obstacles::Obstacles;
use crate::penances::Penances;
use crate::player::Player;

/// Quand il recule, un ennemi vise un point à cette distance derrière lui :
/// assez loin pour contourner l'obstacle auquel il serait adossé.
const RETREAT_LOOKAHEAD: f32 = 150.0;

/// Les ennemis `T` sortis de terre, donc libres d'agir.
pub(super) type Awake<T> = (With<T>, Without<Player>, Without<Emerging>);

/// Ce qu'il faut savoir pour faire marcher un ennemi.
#[derive(SystemParam)]
pub(super) struct Surroundings<'w, 's> {
    time: Res<'w, Time>,
    obstacles: Res<'w, Obstacles>,
    penances: Res<'w, Penances>,
    players: Query<'w, 's, &'static Transform, (With<Player>, Without<Enemy>)>,
}

impl Surroundings<'_, '_> {
    /// Temps écoulé depuis l'image précédente, en secondes.
    pub(super) fn delta_secs(&self) -> f32 {
        self.time.delta_secs()
    }

    /// Position du moine, s'il est en jeu.
    pub(super) fn monk(&self) -> Option<Vec2> {
        player_position(&self.players)
    }

    /// Les obstacles de l'étage.
    pub(super) fn obstacles(&self) -> &Obstacles {
        &self.obstacles
    }

    /// Longueur du pas, à cette image, d'un ennemi qui va à `speed` pixels par
    /// seconde. L'encens le ralentit, la célérité l'accélère.
    pub(super) fn stride(&self, speed: f32, is_incensed: bool) -> f32 {
        speed
            * self.penances.enemy_speed_factor()
            * Incensed::speed_factor(is_incensed)
            * self.time.delta_secs()
    }

    /// Le pas de `stride` pixels d'un corps de rayon `radius` vers `goal`, en
    /// contournant les obstacles.
    pub(super) fn step_towards(&self, from: Vec2, goal: Vec2, radius: f32, stride: f32) -> Vec2 {
        let waypoint = self.obstacles.next_step_towards(from, goal, radius);
        (waypoint - from).clamp_length_max(stride)
    }
}

/// Le pas de `from` vers `target`, de `stride` pixels au plus, sans s'en
/// approcher à moins de `stop_distance`.
pub(super) fn step_up_to(from: Vec2, target: Vec2, stop_distance: f32, stride: f32) -> Vec2 {
    let offset = target - from;
    let room_left = (offset.length() - stop_distance).max(0.0);
    offset.normalize_or_zero() * stride.min(room_left)
}

/// Un point loin derrière `from`, à l'opposé de `threat`.
pub(super) fn retreat_from(from: Vec2, threat: Vec2) -> Vec2 {
    from - (threat - from).normalize_or_zero() * RETREAT_LOOKAHEAD
}

/// Où veut aller un ennemi en `from` qui garde le moine, en `target`, entre
/// `min` et `max` pixels : reculer s'il est trop près, le rejoindre s'il est
/// trop loin ou caché, et sinon rester là.
pub(super) fn keep_distance(
    from: Vec2,
    target: Vec2,
    (min, max): (f32, f32),
    obstacles: &Obstacles,
) -> Option<Vec2> {
    let distance = from.distance(target);
    if distance < min {
        Some(retreat_from(from, target))
    } else if distance > max || obstacles.hide(from, target) {
        Some(target)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RANGE: (f32, f32) = (200.0, 400.0);

    #[test]
    fn backs_away_when_the_monk_is_too_close() {
        let goal = keep_distance(Vec2::ZERO, Vec2::X * 100.0, RANGE, &Obstacles::default());
        assert_eq!(goal, Some(Vec2::NEG_X * RETREAT_LOOKAHEAD));
    }

    #[test]
    fn comes_closer_when_the_monk_is_too_far() {
        let monk = Vec2::Y * 500.0;
        let goal = keep_distance(Vec2::ZERO, monk, RANGE, &Obstacles::default());
        assert_eq!(goal, Some(monk));
    }

    #[test]
    fn holds_position_at_a_good_distance() {
        let goal = keep_distance(Vec2::ZERO, Vec2::X * 300.0, RANGE, &Obstacles::default());
        assert_eq!(goal, None);
    }

    #[test]
    fn stops_at_the_requested_distance() {
        assert_eq!(
            step_up_to(Vec2::ZERO, Vec2::X * 500.0, 40.0, 10.0),
            Vec2::X * 10.0
        );
        assert_eq!(
            step_up_to(Vec2::ZERO, Vec2::X * 44.0, 40.0, 10.0),
            Vec2::X * 4.0
        );
        assert_eq!(
            step_up_to(Vec2::ZERO, Vec2::X * 10.0, 40.0, 10.0),
            Vec2::ZERO
        );
    }
}
