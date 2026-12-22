//! Le « cerveau » du boss : quelle attaque il lance, et quand.
//!
//! C'est une petite machine à états, sans rien de Bevy dedans : on lui dit
//! combien de temps a passé, elle répond l'ordre à exécuter (s'il y en a un).
//! Les systèmes du boss se chargent ensuite de tirer ou de foncer.
//!
//! Le boss enchaîne toujours les mêmes attaques, dans cet ordre :
//! éventail, cercle, charge, éventail, cercle, charge… avec une pause
//! entre chaque. Un ordre fixe se lit et s'apprend : c'est voulu.

/// Les attaques du boss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Attack {
    /// Une salve de maléfices en éventail, vers le moine.
    Fan,
    /// Un cercle de maléfices tout autour du boss.
    Ring,
    /// Le boss s'arrête, se prépare, puis fonce en ligne droite.
    Charge,
}

/// L'ordre fixe des attaques.
const ATTACK_CYCLE: [Attack; 3] = [Attack::Fan, Attack::Ring, Attack::Charge];

/// Les deux phases du combat : le boss s'énerve à mi-vie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    /// Première moitié de sa vie : rythme normal.
    Calm,
    /// Seconde moitié : pauses plus courtes, salves plus fournies.
    Enraged,
}

impl Phase {
    /// Pause entre deux attaques, en secondes.
    fn rest_duration(self) -> f32 {
        match self {
            Self::Calm => 1.6,
            Self::Enraged => 0.9,
        }
    }

    /// Temps de préparation avant une charge, en secondes : le joueur
    /// voit le boss se ramasser et a le temps de s'écarter.
    fn wind_up_duration(self) -> f32 {
        match self {
            Self::Calm => 0.8,
            Self::Enraged => 0.55,
        }
    }
}

/// Durée d'une charge, en secondes.
const CHARGE_DURATION: f32 = 0.6;
/// Pause avant la toute première attaque, une fois le boss sorti de terre :
/// le joueur le découvre.
const FIRST_ATTACK_DELAY: f32 = 0.7;

/// Ce que fait le boss en ce moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    /// Entre deux attaques : il se rapproche lentement du moine.
    Resting,
    /// Immobile, il se prépare à charger.
    WindingUp,
    /// Il fonce en ligne droite.
    Charging,
}

/// Un ordre donné par le cerveau aux systèmes du boss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Order {
    /// Tirer une salve (éventail ou cercle).
    Volley(Attack),
    /// Commencer à se préparer pour une charge.
    WindUp,
    /// Foncer maintenant, vers le moine.
    Charge,
}

/// État du cerveau du boss.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Brain {
    phase: Phase,
    action: Action,
    /// Temps restant dans l'action en cours, en secondes.
    remaining: f32,
    /// Position de la prochaine attaque dans [`ATTACK_CYCLE`].
    next_attack: usize,
}

impl Default for Brain {
    fn default() -> Self {
        Self {
            phase: Phase::Calm,
            action: Action::Resting,
            remaining: FIRST_ATTACK_DELAY,
            next_attack: 0,
        }
    }
}

impl Brain {
    /// La phase du combat.
    pub(super) fn phase(&self) -> Phase {
        self.phase
    }

    /// Ce que fait le boss en ce moment.
    pub(super) fn action(&self) -> Action {
        self.action
    }

    /// Temps restant dans l'action en cours, en secondes.
    pub(super) fn remaining(&self) -> f32 {
        self.remaining
    }

    /// La prochaine attaque et le temps qui reste avant elle, en secondes,
    /// si le boss est entre deux attaques.
    pub(super) fn upcoming_attack(&self) -> Option<(Attack, f32)> {
        (self.action == Action::Resting).then(|| {
            (
                ATTACK_CYCLE[self.next_attack % ATTACK_CYCLE.len()],
                self.remaining,
            )
        })
    }

    /// Passe en seconde phase. Renvoie vrai seulement la première fois.
    pub(super) fn enrage(&mut self) -> bool {
        let first_time = self.phase == Phase::Calm;
        self.phase = Phase::Enraged;
        first_time
    }

    /// Fait avancer le temps de `delta` secondes et renvoie l'ordre à
    /// exécuter quand l'action en cours se termine.
    pub(super) fn tick(&mut self, delta: f32) -> Option<Order> {
        self.remaining -= delta;
        if self.remaining > 0.0 {
            return None;
        }
        match self.action {
            Action::Resting => Some(self.start_next_attack()),
            Action::WindingUp => {
                self.switch_to(Action::Charging, CHARGE_DURATION);
                Some(Order::Charge)
            }
            Action::Charging => {
                self.switch_to(Action::Resting, self.phase.rest_duration());
                None
            }
        }
    }

    /// Lance l'attaque suivante du cycle.
    fn start_next_attack(&mut self) -> Order {
        let attack = ATTACK_CYCLE[self.next_attack % ATTACK_CYCLE.len()];
        self.next_attack = (self.next_attack + 1) % ATTACK_CYCLE.len();
        match attack {
            Attack::Fan | Attack::Ring => {
                self.switch_to(Action::Resting, self.phase.rest_duration());
                Order::Volley(attack)
            }
            Attack::Charge => {
                self.switch_to(Action::WindingUp, self.phase.wind_up_duration());
                Order::WindUp
            }
        }
    }

    fn switch_to(&mut self, action: Action, duration: f32) {
        self.action = action;
        self.remaining = duration;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fait avancer le cerveau par pas de 0,1 s et note les ordres reçus.
    fn orders_during(brain: &mut Brain, seconds: f32) -> Vec<Order> {
        let mut orders = Vec::new();
        let mut elapsed = 0.0;
        // Petite marge : les sommes de 0,1 ne tombent jamais tout à fait juste.
        while elapsed < seconds - 0.05 {
            orders.extend(brain.tick(0.1));
            elapsed += 0.1;
        }
        orders
    }

    #[test]
    fn waits_before_the_first_attack() {
        let mut brain = Brain::default();
        assert_eq!(
            orders_during(&mut brain, FIRST_ATTACK_DELAY - 0.2),
            Vec::new()
        );
    }

    #[test]
    fn attacks_follow_the_cycle() {
        let mut brain = Brain::default();
        let orders = orders_during(&mut brain, 10.0);
        assert_eq!(
            orders[..4],
            [
                Order::Volley(Attack::Fan),
                Order::Volley(Attack::Ring),
                Order::WindUp,
                Order::Charge,
            ]
        );
        assert_eq!(orders[4], Order::Volley(Attack::Fan));
    }

    #[test]
    fn stands_still_while_winding_up_then_charges() {
        let mut brain = Brain::default();
        orders_during(&mut brain, 10.0);
        while brain.action() != Action::WindingUp {
            brain.tick(0.1);
        }
        let order = orders_during(&mut brain, Phase::Calm.wind_up_duration() + 0.1);
        assert_eq!(order, vec![Order::Charge]);
        assert_eq!(brain.action(), Action::Charging);
    }

    #[test]
    fn announces_the_next_attack_only_while_resting() {
        let mut brain = Brain::default();
        assert_eq!(
            brain.upcoming_attack(),
            Some((Attack::Fan, FIRST_ATTACK_DELAY))
        );
        brain.tick(FIRST_ATTACK_DELAY);
        assert_eq!(
            brain.upcoming_attack(),
            Some((Attack::Ring, Phase::Calm.rest_duration()))
        );
        while brain.action() != Action::WindingUp {
            brain.tick(0.1);
        }
        assert_eq!(brain.upcoming_attack(), None);
    }

    #[test]
    fn enraged_boss_attacks_more_often() {
        let mut calm = Brain::default();
        let mut enraged = Brain::default();
        assert!(enraged.enrage());
        let calm_orders = orders_during(&mut calm, 20.0).len();
        let enraged_orders = orders_during(&mut enraged, 20.0).len();
        assert!(enraged_orders > calm_orders);
    }

    #[test]
    fn enrages_only_once() {
        let mut brain = Brain::default();
        assert!(brain.enrage());
        assert!(!brain.enrage());
        assert_eq!(brain.phase(), Phase::Enraged);
    }
}
