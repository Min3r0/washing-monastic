//! La pose du moine et le côté où il est tourné (logique pure).

use bevy::prelude::*;

/// Il se tourne de dos quand il va plus vers le haut que sur les côtés, avec
/// une petite préférence pour le dos en diagonale.
const BACK_VIEW_SLOPE: f32 = 0.7;

/// Ce que le moine est en train de faire.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(super) enum Pose {
    /// Il apparaît au début de la run.
    #[default]
    Arriving,
    Idle,
    Walking,
    /// Il se sert de son arme.
    Attacking {
        walking: bool,
    },
    /// Il charge un coup plus fort, ou le donne.
    Charging {
        walking: bool,
    },
    /// Il lève son arme avant de s'en servir.
    Raising {
        walking: bool,
    },
    /// Il la baisse après s'en être servi.
    Lowering {
        walking: bool,
    },
    /// Il pare un coup avec son arme.
    Parrying {
        walking: bool,
    },
    /// Il rattrape l'arme qu'il avait lancée.
    Catching {
        walking: bool,
    },
    /// Il vient de prendre un coup.
    Hurt,
    /// Il tombe : la run est finie.
    Falling,
}

/// De quel côté le moine est tourné.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Facing {
    pub(super) right: bool,
    pub(super) back: bool,
}

impl Default for Facing {
    fn default() -> Self {
        Self {
            right: true,
            back: false,
        }
    }
}

impl Pose {
    /// Vrai si le moine se sert de son arme : l'animation suit alors le geste.
    pub(super) fn is_gesture(self) -> bool {
        matches!(
            self,
            Self::Raising { .. }
                | Self::Attacking { .. }
                | Self::Charging { .. }
                | Self::Parrying { .. }
                | Self::Lowering { .. }
                | Self::Catching { .. }
        )
    }
}

impl Facing {
    /// Se tourne vers `direction`. Tout droit vers le haut ou le bas, il
    /// garde son côté gauche ou droit.
    pub(super) fn towards(self, direction: Vec2) -> Self {
        if direction == Vec2::ZERO {
            return self;
        }
        Self {
            right: if direction.x == 0.0 {
                self.right
            } else {
                direction.x > 0.0
            },
            back: direction.y > BACK_VIEW_SLOPE * direction.x.abs(),
        }
    }

    /// Faut-il retourner l'image ? De face, il est dessiné tourné vers la
    /// droite ; de dos, vers la gauche.
    pub(super) fn is_mirrored(self) -> bool {
        self.right == self.back
    }
}

/// Ce que le moine fait de son arme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Raise,
    Attack,
    ChargedAttack,
    Parry,
    Lower,
    Catch,
}

/// Ce que le joueur demande au moine.
#[derive(Debug, Clone, Copy)]
pub(super) struct Orders {
    pub(super) action: Option<Action>,
    pub(super) walking: bool,
}

/// La pose du moine en vie, selon ce qu'on lui demande. `reaction` est ce
/// qu'il fait de lui-même : arriver ou grimacer.
///
/// Attaquer passe avant grimacer, pour que le geste reste lisible, grimacer
/// avant rattraper ou baisser son arme, et agir coupe l'arrivée.
pub(super) fn living_pose(orders: Orders, reaction: Option<Pose>) -> Pose {
    let Orders { action, walking } = orders;
    match (action, reaction) {
        (Some(Action::Raise), _) => Pose::Raising { walking },
        (Some(Action::Attack), _) => Pose::Attacking { walking },
        (Some(Action::ChargedAttack), _) => Pose::Charging { walking },
        (Some(Action::Parry), _) => Pose::Parrying { walking },
        (_, Some(Pose::Hurt)) => Pose::Hurt,
        (Some(Action::Lower), _) => Pose::Lowering { walking },
        (Some(Action::Catch), _) => Pose::Catching { walking },
        (None, _) if walking => Pose::Walking,
        (None, Some(pose)) => pose,
        (None, None) => Pose::Idle,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTHING: Orders = Orders {
        action: None,
        walking: false,
    };
    const WALK: Orders = Orders {
        action: None,
        walking: true,
    };
    const ATTACK: Orders = Orders {
        action: Some(Action::Attack),
        walking: false,
    };

    #[test]
    fn he_shows_his_back_when_going_up() {
        let up = Facing::default().towards(Vec2::Y);
        assert!(up.back);
        assert!(!Facing::default().towards(Vec2::NEG_Y).back);
        assert!(!Facing::default().towards(Vec2::X).back);
    }

    #[test]
    fn he_keeps_his_side_when_going_straight_down() {
        let left = Facing::default().towards(Vec2::NEG_X);
        assert!(!left.right);
        assert_eq!(left.towards(Vec2::NEG_Y), left);
        assert_eq!(left.towards(Vec2::ZERO), left);
    }

    #[test]
    fn images_are_mirrored_on_the_side_they_are_not_drawn_for() {
        let front_right = Facing::default();
        let front_left = front_right.towards(Vec2::NEG_X);
        assert!(!front_right.is_mirrored());
        assert!(front_left.is_mirrored());
        // De dos, c'est l'inverse.
        assert!(front_right.towards(Vec2::Y).is_mirrored());
        assert!(!front_left.towards(Vec2::Y).is_mirrored());
    }

    #[test]
    fn he_stands_still_without_orders() {
        assert_eq!(living_pose(NOTHING, None), Pose::Idle);
    }

    #[test]
    fn acting_cuts_the_arrival_short() {
        let arriving = Some(Pose::Arriving);
        assert_eq!(living_pose(NOTHING, arriving), Pose::Arriving);
        assert_eq!(living_pose(WALK, arriving), Pose::Walking);
        assert_eq!(
            living_pose(ATTACK, arriving),
            Pose::Attacking { walking: false }
        );
    }

    #[test]
    fn a_wound_interrupts_walking_but_not_attacking() {
        let hurt = Some(Pose::Hurt);
        assert_eq!(living_pose(WALK, hurt), Pose::Hurt);
        assert_eq!(
            living_pose(ATTACK, hurt),
            Pose::Attacking { walking: false }
        );
    }

    #[test]
    fn a_wound_interrupts_lowering_but_not_raising() {
        let orders = |action| Orders {
            action: Some(action),
            walking: false,
        };
        let hurt = Some(Pose::Hurt);
        assert_eq!(
            living_pose(orders(Action::Raise), hurt),
            Pose::Raising { walking: false }
        );
        assert_eq!(living_pose(orders(Action::Lower), hurt), Pose::Hurt);
    }

    #[test]
    fn a_wound_interrupts_catching_but_walking_does_not() {
        let catch = Orders {
            action: Some(Action::Catch),
            walking: true,
        };
        assert_eq!(living_pose(catch, None), Pose::Catching { walking: true });
        assert_eq!(living_pose(catch, Some(Pose::Hurt)), Pose::Hurt);
    }
}
