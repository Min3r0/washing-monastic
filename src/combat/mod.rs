//! Combat : armes du moine, projectiles, points de vie, touches à distance
//! et au corps à corps, répit après un coup.
//!
//! Le moine porte une seule arme à la fois ([`EquippedWeapon`]) : les hosties,
//! lancées vers la visée, l'encensoir, qui tourne autour de lui, la patène, qui
//! ricoche sur les murs et lui revient, ou l'ostensoir et son rayon de lumière.
//! Les projectiles sont génériques : les ennemis tireurs s'en servent aussi.

use bevy::prelude::*;

use crate::sprites::{SheetSource, sheet_source};

mod censer;
mod contact;
mod flash;
mod health;
mod hits;
mod hosts;
mod monstrance;
mod paten;
mod projectile;
mod recovery;
mod weapon;

#[cfg(test)]
pub(crate) use censer::TURN_SECONDS as CENSER_TURN_SECONDS;
pub use censer::{CenserSwing, Incensed};
pub use contact::ContactDamage;
pub use flash::HurtFlash;
pub use health::{DeathClip, Health, KeepWhenDead};
pub use hits::{Hitbox, Team};
pub use hosts::HostLauncher;
#[cfg(test)]
pub(crate) use monstrance::{
    LOWER_SECONDS as MONSTRANCE_LOWER_SECONDS, RAISE_SECONDS as MONSTRANCE_RAISE_SECONDS,
};
pub use monstrance::{MonstranceBeam, MonstranceGesture};
pub use paten::{PATEN_RADIUS, Paten, PatenGesture, PatenThrower};
pub use projectile::{ImpactClip, Projectile};
pub use recovery::HitRecovery;
pub use weapon::EquippedWeapon;

/// Les effets propres aux armes du moine : encens, patène en vol, rayon…
const WEAPON_EFFECTS: SheetSource = sheet_source!("effets-armes", "fx-armes.json");

/// Gère le tir des armes, la vie des projectiles et les dégâts.
pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            weapon::WeaponPlugin,
            hosts::HostsPlugin,
            censer::CenserPlugin,
            paten::PatenPlugin,
            monstrance::MonstrancePlugin,
            projectile::ProjectilePlugin,
            hits::HitsPlugin,
            contact::ContactPlugin,
            flash::FlashPlugin,
            recovery::RecoveryPlugin,
            health::HealthPlugin,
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
/// les chronomètres avancent, les projectiles avancent, on regarde ce qui
/// touche quoi, puis on retire les projectiles finis et les entités mortes.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum CombatSet {
    /// Les chronomètres du combat avancent (répit après un coup).
    Tick,
    /// Les projectiles avancent.
    MoveProjectiles,
    /// Les projectiles et les corps à corps infligent leurs dégâts.
    ResolveHits,
    /// Les projectiles finis et les entités sans vie disparaissent.
    Cleanup,
}
