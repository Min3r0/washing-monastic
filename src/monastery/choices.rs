//! Ce que le joueur demande devant un socle, un lutrin, une herse, un autel ou
//! la porte.

use bevy::prelude::*;

use super::stations::{NearbyStation, Station, station_near};
use crate::combat::EquippedWeapon;
use crate::controls::{ConfirmIntent, PrayerIntent};
use crate::penances::Penances;
use crate::player::Player;
use crate::prayers::EquippedPrayers;
use crate::ranks::{Career, MonkStats};
use crate::run::RunState;

/// Retient l'endroit devant lequel se trouve le moine.
pub(super) fn find_nearby_station(
    monks: Query<&Transform, With<Player>>,
    mut nearby: ResMut<NearbyStation>,
) {
    let station = monks
        .iter()
        .next()
        .and_then(|monk| station_near(monk.translation.truncate()));
    nearby.set_if_neq(NearbyStation(station));
}

/// Prend l'arme du socle quand le joueur valide.
pub(super) fn take_weapon(
    confirm: Res<ConfirmIntent>,
    nearby: Res<NearbyStation>,
    mut equipped: ResMut<EquippedWeapon>,
) {
    if confirm.0
        && let Some(Station::Weapon(weapon)) = nearby.0
    {
        equipped.set_if_neq(weapon);
    }
}

/// Met la prière du lutrin dans la case dont le joueur appuie sur la touche.
pub(super) fn choose_prayers(
    intent: Res<PrayerIntent>,
    nearby: Res<NearbyStation>,
    mut equipped: ResMut<EquippedPrayers>,
) {
    let Some(Station::Prayer(prayer)) = nearby.0 else {
        return;
    };
    for (slot, wanted) in intent.recite.into_iter().enumerate() {
        if wanted {
            equipped.equip(slot, prayer);
        }
    }
}

/// Allume ou éteint un cierge de la herse, avec les touches des prières : la
/// première éteint, la seconde allume.
pub(super) fn choose_penances(
    intent: Res<PrayerIntent>,
    nearby: Res<NearbyStation>,
    mut penances: ResMut<Penances>,
) {
    let Some(Station::Penance(penance)) = nearby.0 else {
        return;
    };
    let [snuff, light] = intent.recite;
    let mut wanted = *penances;
    if snuff {
        wanted.snuff(penance);
    }
    if light {
        wanted.light(penance);
    }
    penances.set_if_neq(wanted);
}

/// Devant un autel, la touche de la première prière reprend un point de la
/// stat, celle de la seconde en place un.
pub(super) fn train_stats(
    intent: Res<PrayerIntent>,
    nearby: Res<NearbyStation>,
    career: Res<Career>,
    mut stats: ResMut<MonkStats>,
) {
    let Some(Station::Stat(stat)) = nearby.0 else {
        return;
    };
    let [lower, raise] = intent.recite;
    let mut trained = *stats;
    if lower {
        trained.lower(stat);
    }
    if raise {
        trained.raise(stat, *career);
    }
    stats.set_if_neq(trained);
}

/// Part en run quand le joueur valide devant la porte.
pub(super) fn leave_for_a_run(
    confirm: Res<ConfirmIntent>,
    nearby: Res<NearbyStation>,
    mut next_state: ResMut<NextState<RunState>>,
) {
    if confirm.0 && nearby.0 == Some(Station::Door) {
        info!("Le moine part en run");
        next_state.set(RunState::Playing);
    }
}
