//! La grande porte du boss : elle scelle sa salle tant qu'il en reste une
//! autre à purifier, puis s'enfonce dans le sol.

use bevy::prelude::*;

use super::layout::{Corridor, WALL_THICKNESS};
use super::look::DungeonLook;
use super::rooms::{CurrentFloor, Room, RoomStatus};
use crate::run::RunScoped;
use crate::sprites::{Clip, SpriteAnimation, depth_of_ground, one_shot_effect};

/// Place que la porte prend dans le couloir, depuis le sol de la salle, en
/// pixels : le moine s'arrête devant, sans jamais être caché par elle.
///
/// Vue par la tranche, elle dépasse des deux côtés du mur.
const SIDE_DEPTH: f32 = 67.0;
/// Quand la salle est en bas, le moine arrive par derrière : il s'arrête à la
/// hauteur du sommet de la porte.
const BEHIND_DEPTH: f32 = 170.0;

/// La grande porte scellée devant la salle `room`.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct BossGate {
    /// Index de la salle que la porte ferme.
    pub room: usize,
    /// Le sceau qui éclate et la porte qui s'enfonce.
    opening: Clip,
}

/// Longueur de `corridor` occupée par la porte de la salle `room`.
pub(super) fn depth_in_corridor(corridor: &Corridor, room: usize) -> f32 {
    let [(low, _), _] = corridor.doors;
    if corridor.horizontal {
        SIDE_DEPTH
    } else if low == room {
        BEHIND_DEPTH
    } else {
        WALL_THICKNESS
    }
}

/// Dresse la grande porte à l'entrée de chaque salle scellée.
pub(super) fn spawn_boss_gate(
    mut commands: Commands,
    floor: Res<CurrentFloor>,
    look: Res<DungeonLook>,
) {
    for corridor in &floor.0.corridors {
        for (room, door) in corridor.doors {
            let sealed = floor
                .0
                .rooms
                .get(room)
                .is_some_and(|layout| RoomStatus::initial(layout.kind) == RoomStatus::Sealed);
            if !sealed {
                continue;
            }
            let gate = look.boss_gate(corridor);
            let foot = door.min.y;
            commands.spawn((
                BossGate {
                    room,
                    opening: gate.opening.clone(),
                },
                SpriteAnimation::new(&gate.closed),
                Transform::from_xyz(door.center().x, foot, depth_of_ground(foot)),
            ));
        }
    }
}

/// Ouvre la grande porte dès que sa salle n'est plus scellée.
pub(super) fn open_boss_gate(
    mut commands: Commands,
    rooms: Query<(&Room, &RoomStatus), Changed<RoomStatus>>,
    gates: Query<(Entity, &BossGate, &Transform)>,
) {
    for (entity, gate, transform) in &gates {
        let unsealed = rooms
            .iter()
            .any(|(room, status)| room.index == gate.room && *status != RoomStatus::Sealed);
        if unsealed {
            commands.entity(entity).despawn();
            commands.spawn(one_shot_effect(
                SpriteAnimation::new(&gate.opening),
                transform.translation,
            ));
        }
    }
}
