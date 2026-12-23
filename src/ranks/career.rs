//! La carrière du moine : ses mérites et son grade (logique pure).
//!
//! Chaque monstre vaincu rapporte un mérite, et chaque run jouée quelques-uns
//! de plus, gagnée ou perdue. Le grade ne dépend que des mérites : il ne
//! redescend jamais.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Mérites gagnés à chaque run jouée, gagnée ou perdue.
const MERITS_PER_RUN: u32 = 10;
/// Points de stats reçus à chaque grade.
const POINTS_PER_RANK: u32 = 3;

/// Le grade du moine dans l'Église, du plus bas au plus haut.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank {
    /// Il vient d'entrer au monastère.
    #[default]
    Novice,
    /// Moine à part entière.
    Brother,
    /// Prêtre.
    Priest,
    /// Prieur, le second de l'abbé.
    Prior,
    /// Abbé, à la tête du monastère.
    Abbot,
    /// Évêque.
    Bishop,
}

impl Rank {
    /// Tous les grades, du plus bas au plus haut.
    pub const ALL: [Self; 6] = [
        Self::Novice,
        Self::Brother,
        Self::Priest,
        Self::Prior,
        Self::Abbot,
        Self::Bishop,
    ];

    /// Mérites qu'il faut pour atteindre ce grade.
    #[must_use]
    pub fn required_merits(self) -> u32 {
        match self {
            Self::Novice => 0,
            Self::Brother => 30,
            Self::Priest => 90,
            Self::Prior => 180,
            Self::Abbot => 300,
            Self::Bishop => 450,
        }
    }

    /// Nom affiché à l'écran, sans accent : la police par défaut de Bevy ne
    /// les a pas.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Novice => "Novice",
            Self::Brother => "Frere",
            Self::Priest => "Pretre",
            Self::Prior => "Prieur",
            Self::Abbot => "Abbe",
            Self::Bishop => "Eveque",
        }
    }

    /// Le grade suivant, s'il y en a un.
    #[must_use]
    pub fn next(self) -> Option<Self> {
        Self::ALL.into_iter().find(|rank| *rank > self)
    }
}

/// Ce que le moine a accompli depuis ses débuts. C'est gardé d'une run à
/// l'autre.
///
/// Les noms entre guillemets sont ceux du fichier de sauvegarde.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Career {
    #[serde(rename = "runs")]
    runs: u32,
    #[serde(rename = "monstres")]
    monsters: u32,
}

impl Career {
    /// Une run de plus.
    pub fn finish_run(&mut self) {
        self.runs = self.runs.saturating_add(1);
    }

    /// Un monstre vaincu de plus.
    pub fn defeat_monster(&mut self) {
        self.monsters = self.monsters.saturating_add(1);
    }

    /// Runs jouées, gagnées ou perdues.
    #[must_use]
    pub fn runs(self) -> u32 {
        self.runs
    }

    /// Monstres vaincus.
    #[must_use]
    pub fn monsters(self) -> u32 {
        self.monsters
    }

    /// Les mérites, qui font monter en grade.
    #[must_use]
    pub fn merits(self) -> u32 {
        self.runs
            .saturating_mul(MERITS_PER_RUN)
            .saturating_add(self.monsters)
    }

    /// Le grade atteint.
    #[must_use]
    pub fn rank(self) -> Rank {
        Rank::ALL
            .into_iter()
            .rev()
            .find(|rank| self.merits() >= rank.required_merits())
            .unwrap_or_default()
    }

    /// Points de stats reçus en tout, placés ou non.
    #[must_use]
    pub fn stat_points(self) -> u32 {
        let promotions = Rank::ALL
            .into_iter()
            .filter(|rank| *rank > Rank::Novice && *rank <= self.rank());
        promotions.map(|_| POINTS_PER_RANK).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn career(runs: u32, monsters: u32) -> Career {
        Career { runs, monsters }
    }

    #[test]
    fn runs_and_monsters_both_count() {
        assert_eq!(career(0, 0).rank(), Rank::Novice);
        assert_eq!(career(1, 19).rank(), Rank::Novice);
        assert_eq!(career(1, 20).rank(), Rank::Brother);
        assert_eq!(career(3, 0).rank(), Rank::Brother);
        assert_eq!(career(u32::MAX, u32::MAX).rank(), Rank::Bishop);
    }

    #[test]
    fn each_rank_is_harder_to_reach_than_the_last() {
        let steps: Vec<u32> = Rank::ALL
            .into_iter()
            .filter_map(|rank| Some(rank.next()?.required_merits() - rank.required_merits()))
            .collect();
        assert_eq!(steps.len(), Rank::ALL.len() - 1);
        assert!(steps.is_sorted(), "{steps:?}");
    }

    #[test]
    fn each_promotion_gives_points() {
        assert_eq!(career(0, 0).stat_points(), 0);
        assert_eq!(career(3, 0).stat_points(), POINTS_PER_RANK);
        assert_eq!(career(1000, 0).stat_points(), 5 * POINTS_PER_RANK);
    }
}
