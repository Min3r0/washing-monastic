//! Boss de l'étage. La graine en choisit un parmi trois :
//!
//! - `prior` : le Prieur maudit, qui tire des salves et charge ;
//! - `colossus` : le Colosse des ossuaires, lent, qui frappe le sol ;
//! - `abbess` : l'Abbesse aux corbeaux, qui disparaît et tire en spirale.
//!
//! Tous changent de rythme à mi-vie. Ils partagent :
//!
//! - `routine`, l'enchaînement des attaques annoncées ;
//! - `hazard`, les coups qui tombent plus tard à un endroit marqué au sol ;
//! - `health_bar`, la barre de vie en haut de l'écran.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::combat::Health;
use crate::sprites::{ClipLoader, ClipSet, Pivot, SheetSource, sheet_source};

mod abbess;
mod colossus;
mod hazard;
mod health_bar;
mod prior;
mod routine;

pub use hazard::Hazard;
pub use health_bar::{BossHealthBar, BossHealthBarFill};

/// Prépare l'apparence des boss et les fait agir.
pub(super) struct BossPlugin;

impl Plugin for BossPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<health_bar::BossGauge>()
            .add_plugins((
                prior::PriorPlugin,
                colossus::ColossusPlugin,
                abbess::AbbessPlugin,
            ))
            .add_systems(
                Update,
                (
                    hazard::trigger_hazards,
                    health_bar::spawn_boss_health_bar,
                    health_bar::update_boss_health_bar,
                    health_bar::remove_boss_health_bar,
                ),
            );
    }
}

/// Un boss, quel qu'il soit.
#[derive(Component, Debug, Clone, Copy)]
pub struct Boss {
    /// Nom affiché au-dessus de sa barre de vie.
    name: &'static str,
}

/// Les boss du jeu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossKind {
    /// Le Prieur maudit.
    Prior,
    /// Le Colosse des ossuaires.
    Colossus,
    /// L'Abbesse aux corbeaux.
    Abbess,
}

impl BossKind {
    /// Tous les boss : la graine de l'étage en choisit un.
    pub const ALL: [Self; 3] = [Self::Prior, Self::Colossus, Self::Abbess];

    /// Hauteur du centre du corps au-dessus des pieds, en pixels.
    pub(super) fn body_height(self) -> f32 {
        match self {
            Self::Prior => prior::BODY_HEIGHT,
            Self::Colossus => colossus::BODY_HEIGHT,
            Self::Abbess => abbess::BODY_HEIGHT,
        }
    }
}

/// Apparence de tous les boss.
#[derive(SystemParam)]
pub(super) struct BossAssets<'w> {
    prior: Res<'w, prior::PriorAssets>,
    colossus: Res<'w, colossus::ColossusAssets>,
    abbess: Res<'w, abbess::AbbessAssets>,
}

impl BossAssets<'_> {
    /// Fait apparaître le boss `kind` à `position`.
    pub(super) fn spawn(&self, commands: &mut Commands, kind: BossKind, position: Vec2) {
        match kind {
            BossKind::Prior => prior::spawn_prior(commands, &self.prior, position),
            BossKind::Colossus => colossus::spawn_colossus(commands, &self.colossus, position),
            BossKind::Abbess => abbess::spawn_abbess(commands, &self.abbess, position),
        }
    }
}

/// Sous cette part de sa vie, un boss passe en seconde phase.
const ENRAGE_THRESHOLD: f32 = 0.5;

/// Vrai quand il est temps pour un boss vivant de passer en seconde phase.
fn has_lost_half(health: &Health) -> bool {
    !health.is_dead() && health.fraction() <= ENRAGE_THRESHOLD
}

const EFFECT_SHEETS: SheetSource = sheet_source!("effets-boss", "fx-boss.json");
/// Les flammes de la seconde phase brûlent juste derrière le boss.
const AURA_DEPTH: f32 = -0.001;

/// Les effets propres aux boss : cercles d'annonce, pics, crânes, plumes…
fn load_effects(loader: &mut ClipLoader) -> ClipSet {
    loader.load(EFFECT_SHEETS, Pivot::Center)
}

#[cfg(test)]
mod tests;
