//! Les coups des armes qui prennent leur élan (logique pure) : un appui bref
//! donne un coup rapide, un appui maintenu charge un coup plus fort, qui part
//! tout seul une fois prêt. Certaines armes n'ont que le coup rapide.
//!
//! Le moine lève toujours son arme de la même façon ; c'est au bout de cet
//! élan que l'on regarde si le joueur tient encore le bouton.

use bevy::prelude::*;

use super::attack_speed::AttackClock;
use super::{CombatSet, EquippedWeapon, Health, candles, crosier, ferula, rosary};
use crate::controls::{AimIntent, ControlsSet, FireIntent};

/// Fait donner les coups des armes à élan.
pub(super) struct SwingPlugin;

impl Plugin for SwingPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Blow>()
            .add_systems(Update, swing.in_set(CombatSet::Tick).after(ControlsSet));
    }
}

/// Les deux coups d'une arme à élan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlowKind {
    /// Le coup rapide, vers la visée.
    Quick,
    /// Le coup chargé, tout autour du moine.
    Charged,
}

/// Un coup vient de porter.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub(super) struct Blow {
    pub(super) weapon: EquippedWeapon,
    pub(super) kind: BlowKind,
    pub(super) origin: Vec2,
    /// Vers où il est donné (longueur 1).
    pub(super) direction: Vec2,
}

/// Les durées des coups d'une arme, en secondes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct SwingTiming {
    /// L'élan, avant le coup rapide ou le début de la charge.
    pub(super) windup: f32,
    /// La charge, après l'élan, ou `None` pour une arme qui n'a qu'un coup
    /// rapide : il se répète alors tant que le bouton est tenu.
    pub(super) charge: Option<f32>,
    /// Le temps que met le bras à revenir après un coup rapide, puis chargé.
    pub(super) follow_through: [f32; 2],
}

impl SwingTiming {
    /// Les durées de `weapon`, si c'est une arme à élan.
    fn of(weapon: EquippedWeapon) -> Option<Self> {
        match weapon {
            EquippedWeapon::Crosier => Some(crosier::TIMING),
            EquippedWeapon::Ferula => Some(ferula::TIMING),
            EquippedWeapon::Rosary => Some(rosary::TIMING),
            EquippedWeapon::Candles => Some(candles::TIMING),
            _ => None,
        }
    }

    fn follow_through_of(&self, kind: BlowKind) -> f32 {
        let [quick, charged] = self.follow_through;
        match kind {
            BlowKind::Quick => quick,
            BlowKind::Charged => charged,
        }
    }
}

/// Repos entre deux coups, en secondes : on voit chaque geste recommencer.
const REST_SECONDS: f32 = 0.08;

/// Permet à une entité (le moine) de donner les coups d'une arme à élan.
#[derive(Component, Debug, Default)]
pub struct WeaponSwing {
    stage: Stage,
}

/// Où en est le coup, en secondes.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
enum Stage {
    #[default]
    Ready,
    /// L'arme se lève : le coup partira dans `left` secondes.
    WindingUp { left: f32, direction: Vec2 },
    /// Le joueur tient le bouton : le coup chargé partira dans `left` secondes.
    Charging { left: f32, direction: Vec2 },
    /// Le coup est parti depuis `elapsed` secondes ; le bras revient en
    /// `follow_through` secondes.
    Recovering {
        kind: BlowKind,
        elapsed: f32,
        follow_through: f32,
    },
}

/// Le geste d'une arme à élan, pour accorder l'animation du moine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwingGesture {
    /// Le coup que le moine prépare ou vient de donner.
    pub kind: BlowKind,
    /// Temps par rapport au coup, en secondes : négatif avant, positif après.
    pub since_blow: f32,
}

impl WeaponSwing {
    /// Le geste en cours, ou `None` si le moine ne frappe pas.
    #[must_use]
    pub fn gesture(&self) -> Option<SwingGesture> {
        let (kind, since_blow) = match self.stage {
            Stage::WindingUp { left, .. } => (BlowKind::Quick, -left),
            Stage::Charging { left, .. } => (BlowKind::Charged, -left),
            Stage::Recovering {
                kind,
                elapsed,
                follow_through,
            } if elapsed < follow_through => (kind, elapsed),
            Stage::Ready | Stage::Recovering { .. } => return None,
        };
        Some(SwingGesture { kind, since_blow })
    }

    /// Avance de `delta_secs` secondes. `wanted` dit si le joueur attaque,
    /// `aimed` vers où il vise.
    ///
    /// Renvoie le coup donné à cette image et sa direction. Relâcher le bouton
    /// pendant la charge donne tout de suite un coup rapide.
    fn advance(
        &mut self,
        timing: SwingTiming,
        delta_secs: f32,
        wanted: bool,
        aimed: Option<Vec2>,
    ) -> Option<(BlowKind, Vec2)> {
        match &mut self.stage {
            Stage::Ready => {
                if let Some(direction) = aimed.filter(|_| wanted) {
                    self.stage = Stage::WindingUp {
                        left: timing.windup,
                        direction,
                    };
                }
                None
            }
            Stage::WindingUp { left, direction } => {
                *left -= delta_secs;
                *direction = aimed.unwrap_or(*direction);
                let direction = *direction;
                if *left > 0.0 {
                    return None;
                }
                if let Some(charge) = timing.charge.filter(|_| wanted) {
                    self.stage = Stage::Charging {
                        left: charge,
                        direction,
                    };
                    return None;
                }
                Some(self.strike(BlowKind::Quick, direction, timing))
            }
            Stage::Charging { left, direction } => {
                *left -= delta_secs;
                *direction = aimed.unwrap_or(*direction);
                let (is_ready, direction) = (*left <= 0.0, *direction);
                let kind = match (is_ready, wanted) {
                    (true, _) => BlowKind::Charged,
                    (false, false) => BlowKind::Quick,
                    (false, true) => return None,
                };
                Some(self.strike(kind, direction, timing))
            }
            Stage::Recovering {
                elapsed,
                follow_through,
                ..
            } => {
                *elapsed += delta_secs;
                if *elapsed >= *follow_through + REST_SECONDS {
                    self.stage = Stage::Ready;
                }
                None
            }
        }
    }

    fn strike(&mut self, kind: BlowKind, direction: Vec2, timing: SwingTiming) -> (BlowKind, Vec2) {
        self.stage = Stage::Recovering {
            kind,
            elapsed: 0.0,
            follow_through: timing.follow_through_of(kind),
        };
        (kind, direction)
    }
}

fn swing(
    clock: AttackClock,
    fire: Res<FireIntent>,
    aim: Res<AimIntent>,
    weapon: Res<EquippedWeapon>,
    mut blows: MessageWriter<Blow>,
    mut swings: Query<(&mut WeaponSwing, &Transform, Option<&Health>)>,
) {
    let timing = SwingTiming::of(*weapon);
    for (mut swing, transform, health) in &mut swings {
        // Une arme rangée, ou un moine tombé : le coup est abandonné.
        let Some(timing) = timing.filter(|_| !health.is_some_and(Health::is_dead)) else {
            swing.stage = Stage::Ready;
            continue;
        };
        let origin = transform.translation.truncate();
        let aimed = aim.direction_from(origin);
        if let Some((kind, direction)) = swing.advance(timing, clock.delta_secs(), fire.0, aimed) {
            blows.write(Blow {
                weapon: *weapon,
                kind,
                origin,
                direction,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 0.02;
    const TIMING: SwingTiming = SwingTiming {
        windup: 0.2,
        charge: Some(0.4),
        follow_through: [0.3, 0.5],
    };

    /// Tient le bouton `held` secondes puis le relâche. Renvoie les coups
    /// donnés en `total` secondes.
    fn play(swing: &mut WeaponSwing, held: f32, total: f32) -> Vec<(BlowKind, Vec2)> {
        let mut time = 0.0;
        let mut blows = Vec::new();
        while time < total {
            let wanted = time < held;
            let aimed = wanted.then_some(Vec2::X);
            blows.extend(swing.advance(TIMING, FRAME, wanted, aimed));
            time += FRAME;
        }
        blows
    }

    #[test]
    fn a_tap_gives_one_quick_blow() {
        let blows = play(&mut WeaponSwing::default(), 0.1, 2.0);
        assert_eq!(blows, vec![(BlowKind::Quick, Vec2::X)]);
    }

    #[test]
    fn holding_gives_charged_blows_again_and_again() {
        let blows = play(&mut WeaponSwing::default(), 5.0, 5.0);
        assert!((3..=5).contains(&blows.len()), "{} coups", blows.len());
        assert!(blows.iter().all(|(kind, _)| *kind == BlowKind::Charged));
    }

    #[test]
    fn without_a_charge_holding_repeats_the_quick_blow() {
        let timing = SwingTiming {
            charge: None,
            ..TIMING
        };
        let mut swing = WeaponSwing::default();
        let blows: Vec<_> = (0..100)
            .filter_map(|_| swing.advance(timing, FRAME, true, Some(Vec2::X)))
            .collect();
        assert!((3..=4).contains(&blows.len()), "{} coups", blows.len());
        assert!(blows.iter().all(|(kind, _)| *kind == BlowKind::Quick));
    }

    #[test]
    fn letting_go_too_early_gives_a_quick_blow_at_once() {
        let mut swing = WeaponSwing::default();
        assert_eq!(play(&mut swing, 0.4, 0.4), vec![]);
        assert!(swing.gesture().is_some_and(|g| g.kind == BlowKind::Charged));
        let blow = swing.advance(TIMING, FRAME, false, None);
        assert_eq!(blow, Some((BlowKind::Quick, Vec2::X)));
    }

    #[test]
    fn the_gesture_follows_the_blow() {
        let mut swing = WeaponSwing::default();
        swing.advance(TIMING, FRAME, true, Some(Vec2::X));
        assert!(swing.gesture().is_some_and(|g| g.since_blow < 0.0));
        while swing.advance(TIMING, FRAME, false, None).is_none() {}
        assert!(swing.gesture().is_some_and(|g| g.since_blow >= 0.0));
        // Le geste s'arrête avant le coup suivant : l'animation recommence.
        play(&mut swing, 0.0, 0.32);
        assert_eq!(swing.gesture(), None);
        assert_ne!(swing.stage, Stage::Ready);
    }

    #[test]
    fn without_aim_nothing_starts() {
        let mut swing = WeaponSwing::default();
        swing.advance(TIMING, FRAME, true, None);
        assert_eq!(swing.gesture(), None);
    }
}
