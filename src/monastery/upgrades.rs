//! L'achat des améliorations, devant le socle d'une arme.

use bevy::prelude::*;

use super::stations::{NearbyStation, Station};
use crate::coins::Purse;
use crate::combat::{Upgrade, WeaponUpgrades};
use crate::controls::PrayerIntent;

/// Achète le prochain niveau de la branche dont le joueur appuie sur la
/// touche, s'il a assez de deniers. L'arme n'a pas besoin d'être emportée.
pub(super) fn buy_upgrades(
    intent: Res<PrayerIntent>,
    nearby: Res<NearbyStation>,
    mut purse: ResMut<Purse>,
    mut upgrades: ResMut<WeaponUpgrades>,
) {
    let Some(Station::Weapon(weapon)) = nearby.0 else {
        return;
    };
    for (upgrade, wanted) in Upgrade::of(weapon).into_iter().zip(intent.recite) {
        if !wanted {
            continue;
        }
        if let Some(price) = upgrades.next_price(upgrade)
            && purse.spend(price)
        {
            upgrades.raise(upgrade);
            info!("{} : niveau {}", upgrade.label(), upgrades.level(upgrade));
        }
    }
}
