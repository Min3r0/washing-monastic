//! Combat : armes du moine, projectiles, points de vie, touches à distance
//! et au corps à corps, répit après un coup.
//!
//! Le moine porte une seule arme à la fois ([`EquippedWeapon`]) : les hosties,
//! lancées vers la visée, l'encensoir, qui tourne autour de lui, la patène, qui
//! ricoche sur les murs et lui revient, l'ostensoir et son rayon de lumière,
//! le goupillon, qui arrose devant lui, la crosse, qui attire les ennemis, la
//! férule papale, qui frappe le sol et envoie des ondes de lumière, le chapelet,
//! qui rebondit d'un ennemi à l'autre, les cierges, posés au sol, qui tirent tout
//! seuls, ou le missel, qui bloque les coups et renvoie les tirs.
//! Chaque arme s'améliore au monastère ([`WeaponUpgrades`]).
//! Les projectiles sont génériques : les ennemis tireurs s'en servent aussi.

use bevy::prelude::*;

use crate::sprites::{SheetSource, sheet_source};

mod aspergillum;
mod attack_speed;
mod blast;
mod candles;
mod censer;
mod cone;
mod contact;
mod critical;
mod crosier;
mod ferula;
mod flash;
mod health;
mod hits;
mod hosts;
mod knockback;
mod missal;
mod monstrance;
mod paten;
mod projectile;
mod recovery;
mod rosary;
mod stun;
mod swing;
mod upgrades;
mod weapon;

pub use aspergillum::AspergillumSwing;
pub use attack_speed::AttackSpeed;
pub use blast::Blast;
#[cfg(test)]
pub(crate) use censer::TURN_SECONDS as CENSER_TURN_SECONDS;
pub use censer::{CenserSwing, Incensed};
pub use contact::ContactDamage;
pub use critical::CriticalLabel;
pub use flash::HurtFlash;
pub use health::{DeathClip, Health, KeepWhenDead};
pub use hits::{Hitbox, Team};
pub use hosts::HostLauncher;
pub use knockback::Knockback;
#[cfg(test)]
pub(crate) use missal::{
    LOWER_SECONDS as MISSAL_LOWER_SECONDS, PARRY_SECONDS as MISSAL_PARRY_SECONDS,
    RAISE_SECONDS as MISSAL_RAISE_SECONDS,
};
pub use missal::{MissalGesture, MissalGuard};
#[cfg(test)]
pub(crate) use monstrance::{
    LOWER_SECONDS as MONSTRANCE_LOWER_SECONDS, RAISE_SECONDS as MONSTRANCE_RAISE_SECONDS,
};
pub use monstrance::{MonstranceBeam, MonstranceGesture};
pub use paten::{PATEN_RADIUS, Paten, PatenGesture, PatenThrower};
pub use projectile::{ImpactClip, Projectile};
pub use recovery::HitRecovery;
pub use stun::Stunned;
pub use swing::{BlowKind, SwingGesture, WeaponSwing};
#[cfg(test)]
pub(crate) use upgrades::upgraded;
pub use upgrades::{BRANCHES, MAX_LEVEL, Upgrade, WeaponUpgrades};
pub use weapon::EquippedWeapon;

/// Les effets propres aux armes du moine : encens, patène en vol, rayon…
const WEAPON_EFFECTS: SheetSource = sheet_source!("effets-armes", "fx-armes.json");

/// Gère le tir des armes, la vie des projectiles et les dégâts.
pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EquippedWeapon>()
            .init_resource::<WeaponUpgrades>()
            .init_resource::<AttackSpeed>()
            .add_plugins((
                hosts::HostsPlugin,
                censer::CenserPlugin,
                paten::PatenPlugin,
                monstrance::MonstrancePlugin,
                aspergillum::AspergillumPlugin,
                knockback::KnockbackPlugin,
                projectile::ProjectilePlugin,
                hits::HitsPlugin,
                contact::ContactPlugin,
                critical::CriticalPlugin,
                flash::FlashPlugin,
                recovery::RecoveryPlugin,
                health::HealthPlugin,
            ))
            // À part : Bevy n'accepte pas plus de 15 éléments à la suite.
            .add_plugins((
                swing::SwingPlugin,
                crosier::CrosierPlugin,
                ferula::FerulaPlugin,
                rosary::RosaryPlugin,
                candles::CandlesPlugin,
                missal::MissalPlugin,
                stun::StunPlugin,
                blast::BlastPlugin,
            ));
        order_combat_sets(app);
    }
}

/// Range les étapes du combat dans l'ordre de [`CombatSet`].
fn order_combat_sets(app: &mut App) {
    app.configure_sets(
        Update,
        (
            CombatSet::Tick,
            CombatSet::MoveProjectiles,
            CombatSet::ResolveHits,
            CombatSet::Cleanup,
        )
            .chain(),
    );
}

/// Étapes du combat à chaque image, toujours dans cet ordre :
/// les chronomètres avancent, les projectiles et les ennemis repoussés
/// avancent, on regarde ce qui touche quoi, puis on retire les projectiles finis et les entités mortes.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum CombatSet {
    /// Les chronomètres du combat avancent (répit après un coup).
    Tick,
    /// Les projectiles avancent, les ennemis repoussés reculent.
    MoveProjectiles,
    /// Les projectiles et les corps à corps infligent leurs dégâts.
    ResolveHits,
    /// Les projectiles finis et les entités sans vie disparaissent.
    Cleanup,
}
