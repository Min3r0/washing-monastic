//! Apparence de l'étage : murs, sols, couloirs et portes, en formes simples.
//!
//! Le sol d'une salle change de couleur quand elle est purifiée, et ses
//! portes n'apparaissent que tant qu'elles sont fermées.

use bevy::prelude::*;

use super::layout::{RoomKind, WALL_THICKNESS};
use super::rooms::{CurrentFloor, Room, RoomStatus};
use crate::run::RunScoped;

/// Profondeur d'affichage : les murs sous les sols, les portes par-dessus,
/// et tout cela sous les personnages (à 0).
const WALL_Z: f32 = -3.0;
const FLOOR_Z: f32 = -2.0;
const DOOR_Z: f32 = -1.0;

/// Le vide autour des salles : presque noir, pour que les murs ressortent.
pub(super) const VOID_COLOR: Color = Color::srgb(0.05, 0.05, 0.06);
/// Pierre des murs.
const WALL_COLOR: Color = Color::srgb(0.38, 0.35, 0.40);
/// Dalles d'une salle encore souillée.
const FLOOR_COLOR: Color = Color::srgb(0.27, 0.25, 0.30);
/// Dalles rougeâtres de la salle du boss.
const BOSS_FLOOR_COLOR: Color = Color::srgb(0.33, 0.19, 0.20);
/// Dalles claires d'une salle purifiée.
const PURIFIED_FLOOR_COLOR: Color = Color::srgb(0.47, 0.45, 0.40);
/// Bois des portes fermées.
const DOOR_COLOR: Color = Color::srgb(0.42, 0.26, 0.12);

/// Une porte dans le mur de la salle `room` : visible quand elle est fermée.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Door {
    /// Index de la salle à laquelle appartient la porte.
    pub room: usize,
}

/// Les couleurs partagées par tout l'étage.
#[derive(Resource)]
pub(super) struct DungeonPalette {
    wall: Handle<ColorMaterial>,
    floor: Handle<ColorMaterial>,
    boss_floor: Handle<ColorMaterial>,
    purified_floor: Handle<ColorMaterial>,
    door: Handle<ColorMaterial>,
}

/// Un rectangle plein de la couleur `material`, à la profondeur `z`.
/// Il appartient à la run en cours : il disparaît quand on recommence.
fn painted_rect(
    meshes: &mut Assets<Mesh>,
    rect: Rect,
    z: f32,
    material: &Handle<ColorMaterial>,
) -> impl Bundle {
    (
        RunScoped,
        Mesh2d(meshes.add(Rectangle::from_size(rect.size()))),
        MeshMaterial2d(material.clone()),
        Transform::from_translation(rect.center().extend(z)),
    )
}

/// Dessine l'étage en cours : un sol et un mur par salle et par couloir,
/// et les portes (cachées tant qu'elles sont ouvertes).
pub(super) fn spawn_floor_visuals(
    mut commands: Commands,
    floor: Res<CurrentFloor>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let palette = DungeonPalette {
        wall: materials.add(WALL_COLOR),
        floor: materials.add(FLOOR_COLOR),
        boss_floor: materials.add(BOSS_FLOOR_COLOR),
        purified_floor: materials.add(PURIFIED_FLOOR_COLOR),
        door: materials.add(DOOR_COLOR),
    };

    for (index, room) in floor.0.rooms.iter().enumerate() {
        let status = RoomStatus::initial(room.kind);
        let floor_material = floor_material_for(&palette, room.kind, status);
        commands.spawn(painted_rect(
            &mut meshes,
            room.floor.inflate(WALL_THICKNESS),
            WALL_Z,
            &palette.wall,
        ));
        commands.spawn((
            Room { index },
            status,
            painted_rect(&mut meshes, room.floor, FLOOR_Z, &floor_material),
        ));
    }

    for corridor in &floor.0.corridors {
        let walls = if corridor.horizontal {
            Vec2::new(0.0, WALL_THICKNESS)
        } else {
            Vec2::new(WALL_THICKNESS, 0.0)
        };
        let wall_rect = Rect::from_corners(corridor.floor.min - walls, corridor.floor.max + walls);
        commands.spawn(painted_rect(&mut meshes, wall_rect, WALL_Z, &palette.wall));
        commands.spawn(painted_rect(
            &mut meshes,
            corridor.floor,
            FLOOR_Z,
            &palette.purified_floor,
        ));
        for (room, door) in corridor.doors {
            commands.spawn((
                Door { room },
                Visibility::Hidden,
                painted_rect(&mut meshes, door, DOOR_Z, &palette.door),
            ));
        }
    }

    commands.insert_resource(palette);
}

/// Couleur du sol d'une salle selon son rôle et son statut.
fn floor_material_for(
    palette: &DungeonPalette,
    kind: RoomKind,
    status: RoomStatus,
) -> Handle<ColorMaterial> {
    match (status, kind) {
        (RoomStatus::Purified, _) => palette.purified_floor.clone(),
        (_, RoomKind::Boss) => palette.boss_floor.clone(),
        _ => palette.floor.clone(),
    }
}

/// Met à jour le sol et les portes des salles qui changent de statut.
pub(super) fn update_room_visuals(
    floor: Res<CurrentFloor>,
    palette: Option<Res<DungeonPalette>>,
    mut rooms: Query<(&Room, &RoomStatus, &mut MeshMaterial2d<ColorMaterial>), Changed<RoomStatus>>,
    mut doors: Query<(&Door, &mut Visibility)>,
) {
    let Some(palette) = palette else {
        return;
    };
    for (room, status, mut material) in &mut rooms {
        let Some(layout) = floor.0.rooms.get(room.index) else {
            continue;
        };
        material.0 = floor_material_for(&palette, layout.kind, *status);
        let visibility = if status.doors_closed() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        for (_, mut door_visibility) in doors.iter_mut().filter(|(door, _)| door.room == room.index)
        {
            door_visibility.set_if_neq(visibility);
        }
    }
}
