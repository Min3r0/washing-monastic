//! Où et quand tombent les coups du Colosse (logique pure) : une liste de
//! points, chacun avec le temps qui reste avant le coup, en secondes.

use bevy::math::Vec2;

use crate::enemies::boss::routine::Phase;

/// Pics d'une ligne, et distance entre deux pics.
const SPIKES_PER_LINE: u16 = 9;
const SPIKE_SPACING: f32 = 78.0;
/// Distance entre le Colosse et le premier pic.
const FIRST_SPIKE_DISTANCE: f32 = 95.0;
/// Temps avant le premier pic, puis entre deux pics.
const FIRST_SPIKE_DELAY: f32 = 0.35;
const SPIKE_INTERVAL: f32 = 0.09;
/// Angle entre les trois lignes de la seconde phase, en radians.
const LINE_SPREAD: f32 = 0.5;

/// Nombre de crânes, calme puis embrasé.
const SKULL_COUNT: (u16, u16) = (6, 10);
/// Temps avant le premier crâne, puis entre deux crânes.
const FIRST_SKULL_DELAY: f32 = 0.9;
const SKULL_INTERVAL: f32 = 0.16;
/// Les crânes s'éloignent du moine en spirale : distance du deuxième, distance
/// ajoutée à chaque crâne, et angle de l'un à l'autre (l'angle d'or, qui les
/// répartit de tous les côtés).
const SECOND_SKULL_DISTANCE: f32 = 130.0;
const SKULL_SPACING: f32 = 24.0;
const GOLDEN_ANGLE: f32 = 2.4;

/// Les pics lancés depuis `origin` dans la direction `aim` (de longueur 1).
pub(super) fn spikes(origin: Vec2, aim: Vec2, phase: Phase) -> Vec<(Vec2, f32)> {
    let lines: &[f32] = phase.pick(&[0.0], &[0.0, -LINE_SPREAD, LINE_SPREAD]);
    lines
        .iter()
        .flat_map(|&angle| {
            let direction = Vec2::from_angle(angle).rotate(aim);
            (0..SPIKES_PER_LINE).map(move |index| {
                let rank = f32::from(index);
                let distance = FIRST_SPIKE_DISTANCE + SPIKE_SPACING * rank;
                let seconds = FIRST_SPIKE_DELAY + SPIKE_INTERVAL * rank;
                (origin + direction * distance, seconds)
            })
        })
        .collect()
}

/// Les crânes qui tombent : le premier sur le moine, les autres autour.
pub(super) fn skulls(monk: Vec2, phase: Phase) -> Vec<(Vec2, f32)> {
    (0..phase.pick(SKULL_COUNT.0, SKULL_COUNT.1))
        .map(|index| {
            let rank = f32::from(index);
            let distance = if index == 0 {
                0.0
            } else {
                SECOND_SKULL_DISTANCE + SKULL_SPACING * (rank - 1.0)
            };
            let offset = Vec2::from_angle(GOLDEN_ANGLE * rank) * distance;
            (monk + offset, FIRST_SKULL_DELAY + SKULL_INTERVAL * rank)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spikes_run_towards_the_monk() {
        let spikes = spikes(Vec2::ZERO, Vec2::X, Phase::Calm);
        assert!(spikes.iter().all(|(spot, _)| spot.y.abs() < 1e-3));
        assert!(
            spikes
                .windows(2)
                .all(|pair| pair[0].0.x < pair[1].0.x && pair[0].1 < pair[1].1)
        );
    }

    #[test]
    fn rage_brings_more_of_everything() {
        let count = |phase| {
            (
                spikes(Vec2::ZERO, Vec2::X, phase).len(),
                skulls(Vec2::ZERO, phase).len(),
            )
        };
        let (calm, enraged) = (count(Phase::Calm), count(Phase::Enraged));
        assert!(enraged.0 > calm.0 && enraged.1 > calm.1);
    }

    #[test]
    fn the_first_skull_aims_at_the_monk_and_the_others_leave_him_room() {
        let monk = Vec2::new(50.0, -20.0);
        let skulls = skulls(monk, Phase::Enraged);
        assert_eq!(skulls[0].0, monk);
        assert!(
            skulls[1..]
                .iter()
                .all(|(spot, _)| spot.distance(monk) >= SECOND_SKULL_DISTANCE - 1e-3)
        );
    }
}
