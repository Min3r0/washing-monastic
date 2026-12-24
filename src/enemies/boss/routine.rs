//! La routine d'un boss : il enchaîne ses attaques dans un ordre fixe, et
//! annonce chacune avant de frapper. Un ordre fixe se lit et s'apprend.
//!
//! C'est une petite machine à états, sans rien de Bevy dedans : on lui dit
//! combien de temps a passé, elle répond quand une étape commence.

use std::f32::consts::TAU;

use bevy::math::Vec2;

/// Les deux phases d'un combat : le boss s'énerve à mi-vie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    /// Première moitié de sa vie : rythme normal.
    Calm,
    /// Seconde moitié : pauses plus courtes, attaques plus fournies.
    Enraged,
}

impl Phase {
    /// `calm` ou `enraged`, selon la phase.
    pub(super) fn pick<T>(self, calm: T, enraged: T) -> T {
        match self {
            Self::Calm => calm,
            Self::Enraged => enraged,
        }
    }
}

/// Les attaques d'un boss, et leur rythme.
pub(super) trait Attack: Copy + 'static {
    /// L'ordre fixe des attaques.
    const CYCLE: &'static [Self];

    /// Durée de l'annonce, en secondes : le temps qu'a le joueur pour réagir.
    fn preparation(self, phase: Phase) -> f32;

    /// Durée de l'attaque elle-même, en secondes.
    fn strike(self, phase: Phase) -> f32;

    /// Pause entre deux attaques, en secondes.
    fn rest(phase: Phase) -> f32;
}

/// Ce que fait un boss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Step<A> {
    /// Entre deux attaques : il se déplace.
    Resting,
    /// Il annonce cette attaque.
    Preparing(A),
    /// Il frappe.
    Striking(A),
    /// Il hurle : la seconde phase commence.
    Roaring,
}

/// Où en est un boss dans l'enchaînement de ses attaques.
#[derive(Debug, Clone, Copy)]
pub(super) struct Routine<A> {
    phase: Phase,
    step: Step<A>,
    /// Temps restant dans l'étape en cours, en secondes.
    left: f32,
    /// Position de la prochaine attaque dans [`Attack::CYCLE`].
    next_attack: usize,
}

impl<A: Attack> Default for Routine<A> {
    fn default() -> Self {
        Self {
            phase: Phase::Calm,
            step: Step::Resting,
            left: A::rest(Phase::Calm),
            next_attack: 0,
        }
    }
}

impl<A: Attack> Routine<A> {
    pub(super) fn phase(&self) -> Phase {
        self.phase
    }

    pub(super) fn step(&self) -> Step<A> {
        self.step
    }

    /// Temps restant dans l'étape en cours, en secondes.
    pub(super) fn left(&self) -> f32 {
        self.left
    }

    /// Passe en seconde phase en hurlant pendant `seconds` secondes. Renvoie
    /// vrai si c'est fait : une seule fois, et jamais au milieu d'une attaque.
    pub(super) fn enrage(&mut self, seconds: f32) -> bool {
        let is_ready = self.phase == Phase::Calm && matches!(self.step, Step::Resting);
        if is_ready {
            self.phase = Phase::Enraged;
            self.step = Step::Roaring;
            self.left = seconds;
        }
        is_ready
    }

    /// Fait avancer le temps de `delta` secondes. Renvoie l'étape qui
    /// commence, s'il y en a une.
    pub(super) fn tick(&mut self, delta: f32) -> Option<Step<A>> {
        self.left -= delta;
        if self.left > 0.0 {
            return None;
        }
        (self.step, self.left) = match self.step {
            Step::Resting => {
                let attack = A::CYCLE[self.next_attack % A::CYCLE.len()];
                self.next_attack = (self.next_attack + 1) % A::CYCLE.len();
                (Step::Preparing(attack), attack.preparation(self.phase))
            }
            Step::Preparing(attack) => (Step::Striking(attack), attack.strike(self.phase)),
            Step::Striking(_) | Step::Roaring => (Step::Resting, A::rest(self.phase)),
        };
        Some(self.step)
    }
}

/// `count` directions (longueur 1) régulièrement réparties sur un tour complet.
pub(super) fn ring_directions(count: u16) -> impl Iterator<Item = Vec2> {
    (0..count).map(move |index| Vec2::from_angle(TAU * f32::from(index) / f32::from(count)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Blow {
        Left,
        Right,
    }

    impl Attack for Blow {
        const CYCLE: &'static [Self] = &[Self::Left, Self::Right];

        fn preparation(self, _: Phase) -> f32 {
            0.5
        }

        fn strike(self, _: Phase) -> f32 {
            0.5
        }

        fn rest(phase: Phase) -> f32 {
            phase.pick(1.0, 0.5)
        }
    }

    #[test]
    fn announces_every_attack_and_repeats_the_cycle() {
        let mut routine = Routine::<Blow>::default();
        let steps: Vec<_> = (0..7).filter_map(|_| routine.tick(10.0)).collect();
        assert_eq!(
            steps,
            [
                Step::Preparing(Blow::Left),
                Step::Striking(Blow::Left),
                Step::Resting,
                Step::Preparing(Blow::Right),
                Step::Striking(Blow::Right),
                Step::Resting,
                Step::Preparing(Blow::Left),
            ]
        );
    }

    #[test]
    fn enrages_once_and_never_during_an_attack() {
        let mut routine = Routine::<Blow>::default();
        routine.tick(10.0);
        assert!(!routine.enrage(1.0), "il prépare une attaque");
        routine.tick(10.0);
        routine.tick(10.0);
        assert!(routine.enrage(1.0));
        assert_eq!(routine.step(), Step::Roaring);
        assert_eq!(routine.phase(), Phase::Enraged);
        assert_eq!(routine.tick(10.0), Some(Step::Resting));
        assert!(!routine.enrage(1.0));
    }

    #[test]
    fn ring_covers_every_side() {
        let directions: Vec<Vec2> = ring_directions(4).collect();
        for side in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
            assert!(directions.iter().any(|d| d.distance(side) < 1e-4));
        }
    }
}
