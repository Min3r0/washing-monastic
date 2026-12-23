//! L'arme portée par le moine : une seule à la fois, choisie au monastère.
//!
//! Pour ajouter une arme : une variante de [`EquippedWeapon`], sa place dans
//! [`EquippedWeapon::ALL`], son nom et son résumé, puis son comportement dans
//! `combat`, ses gestes dans `player` et son socle dans `monastery`.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// L'arme portée par le moine. Elle est gardée d'une run à l'autre.
///
/// Les noms entre guillemets sont ceux du fichier de sauvegarde : les changer
/// ferait oublier leur arme aux joueurs.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EquippedWeapon {
    /// Les hosties, lancées de loin en rafale.
    #[default]
    #[serde(rename = "hosties")]
    Hosts,
    /// L'encensoir, qui tourne autour du moine.
    #[serde(rename = "encensoir")]
    Censer,
    /// La patène, qui ricoche sur les murs et revient.
    #[serde(rename = "patene")]
    Paten,
    /// L'ostensoir, qui brûle d'un rayon continu.
    #[serde(rename = "ostensoir")]
    Monstrance,
    /// Le goupillon, qui arrose devant le moine.
    #[serde(rename = "goupillon")]
    Aspergillum,
    /// La crosse, qui attire les ennemis et les fauche.
    #[serde(rename = "crosse")]
    Crosier,
    /// La férule papale, qui frappe le sol et fait jaillir la lumière.
    #[serde(rename = "ferule")]
    Ferula,
    /// Le chapelet, qui rebondit d'un ennemi à l'autre.
    #[serde(rename = "chapelet")]
    Rosary,
    /// Les cierges, posés au sol, qui tirent tout seuls.
    #[serde(rename = "cierges")]
    Candles,
    /// Le missel, qui bloque les coups et renvoie les tirs.
    #[serde(rename = "missel")]
    Missal,
}

impl EquippedWeapon {
    /// Toutes les armes, dans l'ordre où le monastère les expose.
    pub const ALL: [Self; 10] = [
        Self::Hosts,
        Self::Censer,
        Self::Paten,
        Self::Monstrance,
        Self::Aspergillum,
        Self::Crosier,
        Self::Ferula,
        Self::Rosary,
        Self::Candles,
        Self::Missal,
    ];

    /// Nom affiché à l'écran, sans accent : la police par défaut de Bevy ne
    /// les a pas.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Hosts => "Hosties",
            Self::Censer => "Encensoir",
            Self::Paten => "Patene",
            Self::Monstrance => "Ostensoir",
            Self::Aspergillum => "Goupillon",
            Self::Crosier => "Crosse",
            Self::Ferula => "Ferule",
            Self::Rosary => "Chapelet",
            Self::Candles => "Cierges",
            Self::Missal => "Missel",
        }
    }

    /// Ce que fait l'arme, en une ligne, sans accent non plus.
    #[must_use]
    pub fn summary(self) -> &'static str {
        match self {
            Self::Hosts => "Une rafale lancee de loin.",
            Self::Censer => "Tourne autour du moine, seme des nuages d'encens.",
            Self::Paten => "Perce les ennemis, ricoche aux murs et revient.",
            Self::Monstrance => "Un rayon de plus en plus fort sur la meme cible.",
            Self::Aspergillum => "Repousse et lave les ennemis juste devant le moine.",
            Self::Crosier => "Attire les ennemis. Maintenir : frappe tout autour.",
            Self::Ferula => "Une onde en ligne. Maintenir : une onde en cercle.",
            Self::Rosary => "Touche un ennemi puis rebondit sur ses voisins.",
            Self::Candles => "Poses au sol, ils tirent sur les ennemis proches.",
            Self::Missal => "Bloque les coups. Leve a temps, il les renvoie.",
        }
    }
}
