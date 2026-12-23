//! Dessine l'étage : dalles, murs, mobilier, torches et barrières des portes.
//!
//! Le sol d'une salle change quand elle est purifiée, et les barrières de ses
//! portes ne brillent que pendant le combat.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::FloorSeed;
use super::decor::{DecorKind, DecorSpot, plan_decor, torch_places};
use super::layout::{RoomKind, doors_of};
use super::look::{Barrier, DecorLook, DungeonLook};
use super::masonry::{
    CORRIDOR_FLOOR_Z, FACE_HEIGHT, MasonryPiece, ROOM_FLOOR_Z, corridor_walls, room_walls,
};
use super::rooms::{CurrentFloor, Room, RoomStatus};
use crate::player::Player;
use crate::run::RunScoped;
use crate::sprites::{
    FRONT_WALL_Z, GROUND_EFFECT_Z, SpriteAnimation, depth_of_ground, one_shot_effect,
};

/// Le tapis est posé sur les dalles, les torches sur les murs, et les
/// barrières par-dessus, sous les personnages.
const CARPET_Z: f32 = -2.9;
pub(crate) const TORCH_Z: f32 = -2.1;
const BARRIER_Z: f32 = -2.0;

/// Le vide autour des salles : presque noir, pour que les murs ressortent.
pub(super) const VOID_COLOR: Color = Color::srgb(0.03, 0.03, 0.04);
/// Taille d'un morceau de tapis, en pixels.
const CARPET_TILE: Vec2 = Vec2::new(72.0, 64.0);
/// Nombre de morceaux entre l'autel et le bout du tapis.
const CARPET_LENGTH: f32 = 5.0;

/// Une porte dans le mur de la salle `room` : sa barrière est visible pendant
/// le combat. La salle du boss a en plus sa [`BossGate`](super::BossGate).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Door {
    /// Index de la salle à laquelle appartient la porte.
    pub room: usize,
}

/// L'animation d'une barrière qui se dissipe, prête à être jouée.
#[derive(Component, Debug)]
pub(super) struct BarrierLook(Barrier);

/// `image` répétée sur tout `rect`, à la profondeur `z`.
/// Elle appartient à la run en cours : elle disparaît quand on recommence.
fn tiled(image: &Handle<Image>, rect: Rect, z: f32) -> impl Bundle + use<> {
    (
        RunScoped,
        Sprite {
            image: image.clone(),
            custom_size: Some(rect.size()),
            image_mode: SpriteImageMode::Tiled {
                tile_x: true,
                tile_y: true,
                stretch_value: 1.0,
            },
            ..default()
        },
        Transform::from_translation(rect.center().extend(z)),
    )
}

/// Dessine les salles et les couloirs de l'étage en cours.
pub(super) fn spawn_floor_visuals(
    mut commands: Commands,
    floor: Res<CurrentFloor>,
    look: Res<DungeonLook>,
) {
    let layout = &floor.0;
    for (index, room) in layout.rooms.iter().enumerate() {
        let status = RoomStatus::initial(room.kind);
        commands.spawn((
            Room { index },
            status,
            tiled(look.floor(room.kind, status), room.floor, ROOM_FLOOR_Z),
        ));
        let doors: Vec<Rect> = doors_of(&layout.corridors, index).collect();
        spawn_masonry(&mut commands, &look, room_walls(room.floor, &doors));
        spawn_torches(
            &mut commands,
            &look,
            room.floor,
            &torch_places(layout, index),
        );
    }
    for corridor in &layout.corridors {
        commands.spawn(tiled(
            look.corridor_floor(),
            corridor.floor,
            CORRIDOR_FLOOR_Z,
        ));
        spawn_masonry(&mut commands, &look, corridor_walls(corridor));
        for (room, door) in corridor.doors {
            // La porte d'un mur du bas passe devant les personnages, comme lui.
            let in_front = !corridor.horizontal && door.center().y > corridor.floor.center().y;
            let z = if in_front { FRONT_WALL_Z } else { BARRIER_Z };
            let barrier = look.barrier(door);
            commands.spawn((
                RunScoped,
                Door { room },
                BarrierLook(barrier.clone()),
                SpriteAnimation::new(&barrier.closed),
                Visibility::Hidden,
                Transform::from_translation(door.center().extend(z)),
            ));
        }
    }
}

/// Dessine une salle calme et sans porte, hors de l'étage : ses dalles, ses
/// murs, et des torches aux abscisses `torches`.
pub(crate) fn spawn_hall(
    commands: &mut Commands,
    look: &DungeonLook,
    floor: Rect,
    torches: &[f32],
) {
    commands.spawn(tiled(look.corridor_floor(), floor, ROOM_FLOOR_Z));
    spawn_masonry(commands, look, room_walls(floor, &[]));
    spawn_torches(commands, look, floor, torches);
}

/// Accroche des torches au mur du fond de la salle `floor`.
fn spawn_torches(commands: &mut Commands, look: &DungeonLook, floor: Rect, places: &[f32]) {
    for &x in places {
        commands.spawn((
            RunScoped,
            SpriteAnimation::new(&look.torch),
            Transform::from_xyz(x, floor.max.y + FACE_HEIGHT / 2.0, TORCH_Z),
        ));
    }
}

fn spawn_masonry(commands: &mut Commands, look: &DungeonLook, pieces: Vec<MasonryPiece>) {
    for piece in pieces {
        commands.spawn(tiled(look.wall(piece.block), piece.rect, piece.z));
    }
}

/// Meuble les salles, et déroule un tapis devant l'autel du boss.
pub(super) fn spawn_decor(
    mut commands: Commands,
    floor: Res<CurrentFloor>,
    seed: Res<FloorSeed>,
    look: Res<DungeonLook>,
) {
    for spot in plan_decor(&floor.0, seed.0) {
        spawn_decor_spot(&mut commands, &look, spot);
        if spot.kind == DecorKind::Altar {
            spawn_carpet(&mut commands, &look, spot.base);
        }
    }
}

/// Pose un meuble au sol.
pub(crate) fn spawn_decor_spot(commands: &mut Commands, look: &DungeonLook, spot: DecorSpot) {
    let DecorSpot { kind, base } = spot;
    let place = (
        RunScoped,
        Transform::from_translation(base.extend(depth_of_ground(base.y))),
    );
    match look.decor(kind) {
        DecorLook::Still(image) => {
            commands.spawn((place, Sprite::from_image(image), Anchor::BOTTOM_CENTER));
        }
        DecorLook::Animated(clip) => {
            commands.spawn((place, SpriteAnimation::new(&clip)));
        }
    }
}

/// Dresse les obstacles au milieu des salles.
pub(super) fn spawn_obstacles(
    mut commands: Commands,
    floor: Res<CurrentFloor>,
    look: Res<DungeonLook>,
) {
    for spot in floor.0.rooms.iter().flat_map(|room| &room.obstacles) {
        // Rangé selon son milieu : on passe derrière comme devant.
        let depth = depth_of_ground(spot.ground_center().y);
        commands.spawn((
            RunScoped,
            Sprite::from_image(look.obstacle(spot.kind)),
            Anchor::BOTTOM_CENTER,
            Transform::from_translation(spot.base().extend(depth)),
        ));
    }
}

/// Déroule le tapis vers le bas depuis `top`, le milieu de son bord haut.
pub(crate) fn spawn_carpet(commands: &mut Commands, look: &DungeonLook, top: Vec2) {
    let length = CARPET_TILE.y * CARPET_LENGTH;
    let middle = top - Vec2::new(0.0, length / 2.0);
    let end = top - Vec2::new(0.0, length + CARPET_TILE.y / 2.0);
    commands.spawn(tiled(
        &look.carpet,
        Rect::from_center_size(middle, Vec2::new(CARPET_TILE.x, length)),
        CARPET_Z,
    ));
    commands.spawn(tiled(
        &look.carpet_end,
        Rect::from_center_size(end, CARPET_TILE),
        CARPET_Z,
    ));
}

/// Met à jour le sol et les barrières des salles qui changent de statut.
pub(super) fn update_room_visuals(
    mut commands: Commands,
    floor: Res<CurrentFloor>,
    look: Res<DungeonLook>,
    mut rooms: Query<(&Room, Ref<RoomStatus>, &mut Sprite), Changed<RoomStatus>>,
    mut doors: Query<(&Door, &BarrierLook, &Transform, &mut Visibility)>,
    players: Query<&Transform, With<Player>>,
) {
    for (room, status, mut sprite) in &mut rooms {
        let kind = floor
            .0
            .rooms
            .get(room.index)
            .map_or(RoomKind::Combat, |layout| layout.kind);
        sprite.image = look.floor(kind, *status).clone();
        // La salle de départ est déjà purifiée quand elle apparaît : pas d'effet.
        let just_purified = *status == RoomStatus::Purified && !status.is_added();
        if just_purified && let Ok(monk) = players.single() {
            commands.spawn(one_shot_effect(
                SpriteAnimation::new(&look.purification),
                monk.translation.with_z(GROUND_EFFECT_Z),
            ));
        }
        for (door, barrier, transform, mut visibility) in &mut doors {
            if door.room != room.index {
                continue;
            }
            visibility.set_if_neq(if status.holds_monk() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            if just_purified {
                commands.spawn(one_shot_effect(
                    SpriteAnimation::new(&barrier.0.opening),
                    transform.translation,
                ));
            }
        }
    }
}
