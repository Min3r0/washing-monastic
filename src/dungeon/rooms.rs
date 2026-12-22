//! Déroulement d'une salle : le moine entre, les portes se ferment, les
//! ennemis apparaissent ; quand ils sont tous vaincus, la salle est purifiée
//! et les portes se rouvrent.
//!
//! La salle du boss reste scellée tant que toutes les autres ne sont pas
//! purifiées.

use bevy::prelude::*;

use super::layout::{FloorLayout, RoomKind};
use super::walls::WalkableArea;
use crate::enemies::{Enemy, EnemyAssets};
use crate::player::Player;

/// Le moine doit être entré de cette distance dans la salle (depuis le bord
/// du sol) pour que les portes se ferment : il ne reste pas coincé dedans.
const ENTRY_DEPTH: f32 = 60.0;
/// Temps entre la fermeture des portes et l'arrivée des ennemis, en secondes.
const ENEMY_ARRIVAL_DELAY: f32 = 0.6;

/// Le plan de l'étage en cours.
#[derive(Resource, Debug, Clone)]
pub struct CurrentFloor(pub FloorLayout);

/// Une salle de l'étage : `index` dans [`FloorLayout::rooms`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Room {
    /// Position de la salle dans le plan.
    pub index: usize,
}

/// Où en est une salle.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub enum RoomStatus {
    /// Salle du boss : portes fermées tant qu'il reste une autre salle à purifier.
    Sealed,
    /// Pas encore visitée : elle attend le moine.
    Dormant,
    /// Portes fermées, les ennemis arrivent dans `remaining` secondes.
    Closing {
        /// Temps restant avant l'arrivée des ennemis, en secondes.
        remaining: f32,
    },
    /// Portes fermées, combat en cours.
    Fighting,
    /// Vidée de ses ennemis : portes ouvertes pour de bon.
    Purified,
}

impl RoomStatus {
    /// Statut de départ d'une salle selon son rôle.
    #[must_use]
    pub fn initial(kind: RoomKind) -> Self {
        match kind {
            RoomKind::Start => Self::Purified,
            RoomKind::Combat => Self::Dormant,
            RoomKind::Boss => Self::Sealed,
        }
    }

    /// Vrai tant que les portes de la salle sont fermées.
    #[must_use]
    pub fn doors_closed(self) -> bool {
        self == Self::Sealed || self.holds_monk()
    }

    /// Vrai tant que le moine est enfermé dans la salle avec ses ennemis.
    #[must_use]
    pub fn holds_monk(self) -> bool {
        matches!(self, Self::Closing { .. } | Self::Fighting)
    }
}

/// Ferme une salle dormante dès que le moine y est bien entré, et marque au
/// sol les endroits où ses ennemis vont apparaître.
pub(super) fn close_room_on_entry(
    mut commands: Commands,
    enemy_assets: EnemyAssets,
    floor: Res<CurrentFloor>,
    players: Query<&Transform, With<Player>>,
    mut rooms: Query<(&Room, &mut RoomStatus)>,
) {
    let Ok(player) = players.single() else {
        return;
    };
    let position = player.translation.truncate();
    for (room, mut status) in &mut rooms {
        let Some(layout) = floor.0.rooms.get(room.index) else {
            continue;
        };
        if *status != RoomStatus::Dormant || !layout.floor.inflate(-ENTRY_DEPTH).contains(position)
        {
            continue;
        }
        *status = RoomStatus::Closing {
            remaining: ENEMY_ARRIVAL_DELAY,
        };
        for spawn in &layout.encounter {
            enemy_assets.announce(
                &mut commands,
                spawn.kind,
                spawn.position,
                ENEMY_ARRIVAL_DELAY,
            );
        }
    }
}

/// Fait apparaître les ennemis d'une salle fermée, après un court délai.
pub(super) fn spawn_room_enemies(
    mut commands: Commands,
    time: Res<Time>,
    floor: Res<CurrentFloor>,
    enemy_assets: EnemyAssets,
    mut rooms: Query<(&Room, &mut RoomStatus)>,
) {
    for (room, mut status) in &mut rooms {
        let RoomStatus::Closing { remaining } = *status else {
            continue;
        };
        let remaining = remaining - time.delta_secs();
        if remaining > 0.0 {
            *status = RoomStatus::Closing { remaining };
            continue;
        }
        if let Some(layout) = floor.0.rooms.get(room.index) {
            for spawn in &layout.encounter {
                enemy_assets.spawn(&mut commands, spawn.kind, spawn.position);
            }
        }
        *status = RoomStatus::Fighting;
    }
}

/// Purifie la salle en combat quand il n'y reste plus d'ennemis.
///
/// Les portes fermées gardent tous les ennemis dans la salle du moine :
/// « plus aucun ennemi » veut donc dire « salle vidée ».
pub(super) fn purify_cleared_rooms(
    enemies: Query<(), With<Enemy>>,
    mut rooms: Query<&mut RoomStatus>,
) {
    if !enemies.is_empty() {
        return;
    }
    for mut status in &mut rooms {
        if *status == RoomStatus::Fighting {
            *status = RoomStatus::Purified;
            info!("Salle purifiée");
        }
    }
}

/// Ouvre la salle du boss quand toutes les autres salles sont purifiées.
pub(super) fn unseal_boss_room(mut rooms: Query<&mut RoomStatus>) {
    let ready = rooms
        .iter()
        .all(|status| matches!(status, RoomStatus::Sealed | RoomStatus::Purified));
    if !ready {
        return;
    }
    for mut status in &mut rooms {
        if *status == RoomStatus::Sealed {
            *status = RoomStatus::Dormant;
            info!("La porte du boss s'ouvre");
        }
    }
}

/// Recalcule le sol praticable quand une salle change de statut.
pub(super) fn update_walkable_area(
    floor: Res<CurrentFloor>,
    mut area: ResMut<WalkableArea>,
    rooms: Query<(&Room, &RoomStatus)>,
    changed: Query<(), Changed<RoomStatus>>,
) {
    if changed.is_empty() {
        return;
    }
    let room_where = |matches: fn(RoomStatus) -> bool| {
        rooms
            .iter()
            .find(|(_, status)| matches(**status))
            .map(|(room, _)| room.index)
    };
    *area = if let Some(index) = room_where(RoomStatus::holds_monk) {
        WalkableArea::single_room(&floor.0, index)
    } else if let Some(index) = room_where(|status| status == RoomStatus::Sealed) {
        WalkableArea::floor_without_room(&floor.0, index)
    } else {
        WalkableArea::whole_floor(&floor.0)
    };
}

/// Vrai quand toutes les salles de l'étage sont purifiées.
pub(super) fn floor_purified(rooms: &Query<&RoomStatus>) -> bool {
    rooms.iter().all(|status| *status == RoomStatus::Purified)
}
