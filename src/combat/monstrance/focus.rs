//! La force du rayon (logique pure) : elle monte tant qu'il reste sur la même
//! cible, et retombe dès qu'il en change ou la perd.

use bevy::prelude::*;

use crate::combat::upgrades::Levels;

/// Points de vie retirés à chaque brûlure. Un rayon plus fort ne brûle pas
/// plus profond, il brûle plus souvent.
const BURN_DAMAGE: f32 = 1.0;
/// Temps passé sur la même cible avant que le rayon devienne fort, en secondes.
const STRONG_AFTER: f32 = 0.75;
/// Temps passé sur la même cible avant sa pleine puissance, en secondes.
pub(in crate::combat) const BLAZING_AFTER: f32 = 2.0;
/// Par combien est multipliée la vitesse à laquelle le rayon monte en
/// puissance, à chaque niveau.
pub(in crate::combat) const KINDLING: Levels<f32> = [1.0, 1.25, 1.6, 2.0];

/// La puissance du rayon.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Power {
    #[default]
    Faint,
    Strong,
    Blazing,
}

impl Power {
    /// La puissance après `held` secondes sur la même cible.
    fn after(held: f32) -> Self {
        if held >= BLAZING_AFTER {
            Self::Blazing
        } else if held >= STRONG_AFTER {
            Self::Strong
        } else {
            Self::Faint
        }
    }

    /// Brûlures par seconde. Pour comparer : cinq hosties par seconde.
    fn burns_per_second(self) -> f32 {
        match self {
            Self::Faint => 3.0,
            Self::Strong => 6.0,
            Self::Blazing => 9.0,
        }
    }
}

/// La cible du rayon, et depuis quand il la tient.
#[derive(Debug, Default)]
pub(super) struct Focus {
    target: Option<Entity>,
    /// Temps passé sur cette cible, en secondes, compté plus vite si le rayon
    /// est amélioré.
    held: f32,
    /// Part de la prochaine brûlure déjà accumulée, de 0 à 1.
    charge: f32,
}

impl Focus {
    pub(super) fn power(&self) -> Power {
        Power::after(self.held)
    }

    /// Garde le rayon sur `target` pendant `delta_secs` secondes ; il monte en
    /// puissance `kindling` fois plus vite. Renvoie les points de vie qu'elle
    /// perd à cette image.
    pub(super) fn burn(&mut self, target: Option<Entity>, delta_secs: f32, kindling: f32) -> f32 {
        if target != self.target {
            *self = Self {
                target,
                ..Self::default()
            };
        }
        if target.is_none() {
            return 0.0;
        }
        self.held += delta_secs * kindling;
        self.charge += self.power().burns_per_second() * delta_secs;
        let burns = self.charge.floor();
        self.charge -= burns;
        burns * BURN_DAMAGE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 0.01;

    fn burn_for(focus: &mut Focus, target: Entity, seconds: f32) -> f32 {
        let mut damage = 0.0;
        let mut elapsed = 0.0;
        while elapsed < seconds {
            damage += focus.burn(Some(target), FRAME, KINDLING[0]);
            elapsed += FRAME;
        }
        damage
    }

    fn two_targets() -> [Entity; 2] {
        let mut world = World::new();
        [world.spawn_empty().id(), world.spawn_empty().id()]
    }

    #[test]
    fn it_burns_harder_and_harder_on_the_same_target() {
        let [target, _] = two_targets();
        let mut focus = Focus::default();
        let first = burn_for(&mut focus, target, 1.0);
        assert_eq!(focus.power(), Power::Strong);
        burn_for(&mut focus, target, 1.5);
        assert_eq!(focus.power(), Power::Blazing);
        assert!(burn_for(&mut focus, target, 1.0) > 2.0 * first);
    }

    #[test]
    fn an_upgraded_beam_blazes_sooner() {
        let [target, _] = two_targets();
        let mut focus = Focus::default();
        let half = BLAZING_AFTER / 2.0;
        focus.burn(Some(target), half, KINDLING[0]);
        assert_eq!(focus.power(), Power::Strong);

        let mut focus = Focus::default();
        focus.burn(Some(target), half, 2.0);
        assert_eq!(focus.power(), Power::Blazing);
    }

    #[test]
    fn changing_or_losing_its_target_weakens_it() {
        let [first, second] = two_targets();
        for next in [Some(second), None] {
            let mut focus = Focus::default();
            burn_for(&mut focus, first, 3.0);
            assert!(focus.burn(next, FRAME, KINDLING[0]) < BURN_DAMAGE);
            assert_eq!(focus.power(), Power::Faint);
        }
    }
}
