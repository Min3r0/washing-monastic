//! Les cinq stats du moine : leur niveau et ce qu'il change (logique pure).

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::Career;

/// Niveau maximal d'une stat.
pub const MAX_LEVEL: u8 = 5;

// Ce que chaque niveau ajoute.
/// Vie : points de vie.
const HEALTH_PER_LEVEL: f32 = 1.0;
/// Force : part de dégâts en plus.
const MIGHT_PER_LEVEL: f32 = 0.10;
/// Ferveur : place dans la réserve de foi.
const FAITH_PER_LEVEL: u8 = 10;
/// Ferveur : part de puissance en plus pour les prières.
const PRAYER_POWER_PER_LEVEL: f32 = 0.10;
/// Ferveur : niveaux qu'il faut pour que la protection arrête un coup de plus.
const LEVELS_PER_SHIELD_HIT: u8 = 3;
/// Grâce : chance qu'un coup soit critique.
const CRITICAL_CHANCE_PER_LEVEL: f32 = 0.05;
/// Grâce : chance qu'un ennemi laisse deux fois plus de deniers.
const DOUBLE_COINS_CHANCE_PER_LEVEL: f32 = 0.10;
/// Cadence : part de vitesse d'attaque en plus.
const ATTACK_SPEED_PER_LEVEL: f32 = 0.08;

/// Une stat du moine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stat {
    /// Vie : des points de vie en plus.
    Vitality,
    /// Force : des coups plus forts.
    Might,
    /// Ferveur : plus de foi, et des prières plus puissantes.
    Fervor,
    /// Grâce : la chance (coups critiques, meilleur butin).
    Grace,
    /// Cadence : des attaques plus rapides.
    Tempo,
}

impl Stat {
    /// Toutes les stats, dans l'ordre où le monastère les expose.
    pub const ALL: [Self; 5] = [
        Self::Vitality,
        Self::Might,
        Self::Fervor,
        Self::Grace,
        Self::Tempo,
    ];

    /// Nom affiché à l'écran, sans accent : la police par défaut de Bevy ne
    /// les a pas.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Vitality => "Vie",
            Self::Might => "Force",
            Self::Fervor => "Ferveur",
            Self::Grace => "Grace",
            Self::Tempo => "Cadence",
        }
    }

    /// Ce qu'apporte chaque niveau, en une ligne, sans accent non plus.
    #[must_use]
    pub fn summary(self) -> &'static str {
        match self {
            Self::Vitality => "Par niveau : 1 point de vie en plus.",
            Self::Might => "Par niveau : 10 % de degats en plus.",
            Self::Fervor => "Par niveau : 10 foi max, prieres 10 % plus fortes.",
            Self::Grace => "Par niveau : 5 % de critiques, 10 % de butin double.",
            Self::Tempo => "Par niveau : attaques 8 % plus rapides.",
        }
    }
}

/// Le niveau de chaque stat du moine. Il est gardé d'une run à l'autre.
///
/// Les noms entre guillemets sont ceux du fichier de sauvegarde : les changer
/// ferait oublier leurs stats aux joueurs.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MonkStats {
    #[serde(rename = "vie")]
    vitality: u8,
    #[serde(rename = "force")]
    might: u8,
    #[serde(rename = "ferveur")]
    fervor: u8,
    #[serde(rename = "grace")]
    grace: u8,
    #[serde(rename = "cadence")]
    tempo: u8,
}

impl MonkStats {
    /// Le niveau de `stat`, de 0 à [`MAX_LEVEL`].
    #[must_use]
    pub fn level(self, stat: Stat) -> u8 {
        let level = match stat {
            Stat::Vitality => self.vitality,
            Stat::Might => self.might,
            Stat::Fervor => self.fervor,
            Stat::Grace => self.grace,
            Stat::Tempo => self.tempo,
        };
        // Une sauvegarde modifiée à la main peut contenir n'importe quoi.
        level.min(MAX_LEVEL)
    }

    fn set_level(&mut self, stat: Stat, level: u8) {
        let slot = match stat {
            Stat::Vitality => &mut self.vitality,
            Stat::Might => &mut self.might,
            Stat::Fervor => &mut self.fervor,
            Stat::Grace => &mut self.grace,
            Stat::Tempo => &mut self.tempo,
        };
        *slot = level;
    }

    /// Points que `career` a rapportés et qui ne sont pas encore placés.
    #[must_use]
    pub fn points_left(self, career: Career) -> u32 {
        let placed: u32 = Stat::ALL
            .map(|stat| u32::from(self.level(stat)))
            .iter()
            .sum();
        career.stat_points().saturating_sub(placed)
    }

    /// Place un point dans `stat`, s'il en reste un et qu'elle n'est pas au
    /// maximum. Renvoie vrai si le point est placé.
    pub fn raise(&mut self, stat: Stat, career: Career) -> bool {
        let level = self.level(stat);
        let allowed = level < MAX_LEVEL && self.points_left(career) > 0;
        if allowed {
            self.set_level(stat, level + 1);
        }
        allowed
    }

    /// Reprend un point de `stat`, pour le placer ailleurs. Renvoie faux s'il
    /// n'y en avait pas.
    pub fn lower(&mut self, stat: Stat) -> bool {
        let level = self.level(stat);
        if level > 0 {
            self.set_level(stat, level - 1);
        }
        level > 0
    }

    fn level_of(self, stat: Stat) -> f32 {
        f32::from(self.level(stat))
    }

    /// Points de vie en plus (Vie).
    #[must_use]
    pub fn extra_health(self) -> f32 {
        HEALTH_PER_LEVEL * self.level_of(Stat::Vitality)
    }

    /// Par combien les dégâts du moine sont multipliés (Force).
    #[must_use]
    pub fn might(self) -> f32 {
        1.0 + MIGHT_PER_LEVEL * self.level_of(Stat::Might)
    }

    /// Foi que la réserve contient en plus (Ferveur).
    #[must_use]
    pub fn extra_faith(self) -> u32 {
        u32::from(FAITH_PER_LEVEL) * u32::from(self.level(Stat::Fervor))
    }

    /// Par combien les effets des prières sont multipliés (Ferveur) : soins,
    /// dégâts, durée.
    #[must_use]
    pub fn prayer_power(self) -> f32 {
        1.0 + PRAYER_POWER_PER_LEVEL * self.level_of(Stat::Fervor)
    }

    /// Coups que la protection arrête en plus (Ferveur).
    #[must_use]
    pub fn extra_shield_hits(self) -> u8 {
        self.level(Stat::Fervor) / LEVELS_PER_SHIELD_HIT
    }

    /// Chance qu'un coup soit critique, de 0 à 1 (Grâce).
    #[must_use]
    pub fn critical_chance(self) -> f32 {
        CRITICAL_CHANCE_PER_LEVEL * self.level_of(Stat::Grace)
    }

    /// Chance qu'un ennemi laisse deux fois plus de deniers, de 0 à 1 (Grâce).
    #[must_use]
    pub fn double_coins_chance(self) -> f32 {
        DOUBLE_COINS_CHANCE_PER_LEVEL * self.level_of(Stat::Grace)
    }

    /// Par combien la vitesse d'attaque est multipliée (Cadence).
    #[must_use]
    pub fn attack_speed(self) -> f32 {
        1.0 + ATTACK_SPEED_PER_LEVEL * self.level_of(Stat::Tempo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn career_with_points() -> Career {
        let mut career = Career::default();
        for _ in 0..100 {
            career.finish_run();
        }
        career
    }

    #[test]
    fn a_novice_has_no_point_to_place() {
        let mut stats = MonkStats::default();
        assert!(!stats.raise(Stat::Might, Career::default()));
        assert_eq!(stats, MonkStats::default());
    }

    #[test]
    fn a_placed_point_is_spent_then_can_be_taken_back() {
        let career = career_with_points();
        let mut stats = MonkStats::default();
        let points = stats.points_left(career);

        assert!(stats.raise(Stat::Grace, career));
        assert_eq!(stats.level(Stat::Grace), 1);
        assert_eq!(stats.points_left(career), points - 1);

        assert!(stats.lower(Stat::Grace));
        assert!(!stats.lower(Stat::Grace));
        assert_eq!(stats.points_left(career), points);
    }

    #[test]
    fn a_stat_stops_at_its_maximum() {
        let career = career_with_points();
        let mut stats = MonkStats::default();
        for _ in 0..MAX_LEVEL {
            assert!(stats.raise(Stat::Tempo, career));
        }
        assert!(!stats.raise(Stat::Tempo, career));
        assert_eq!(stats.level(Stat::Tempo), MAX_LEVEL);
    }

    #[test]
    fn even_a_bishop_has_to_choose() {
        let every_level = u32::from(MAX_LEVEL) * 5;
        assert!(career_with_points().stat_points() < every_level);
    }

    #[test]
    fn without_points_nothing_changes() {
        let stats = MonkStats::default();
        for factor in [stats.might(), stats.prayer_power(), stats.attack_speed()] {
            assert!((factor - 1.0).abs() < 1e-6);
        }
        for bonus in [
            stats.extra_health(),
            stats.critical_chance(),
            stats.double_coins_chance(),
        ] {
            assert!(bonus.abs() < 1e-6);
        }
        assert_eq!((stats.extra_faith(), stats.extra_shield_hits()), (0, 0));
    }
}
