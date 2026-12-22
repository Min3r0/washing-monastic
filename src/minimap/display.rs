//! Dessin de la minicarte, en haut à droite de l'écran, dans son cadre de
//! pierre : un rectangle par salle et par couloir révélés, une icône pour ce
//! qu'on sait de la salle, un bord doré autour de celle du moine, et la tête
//! du moine là où il se trouve.

use bevy::prelude::*;

use super::ExploredRooms;
use super::icons::{MinimapIcon, MinimapImages, is_purified};
use super::plan::{MinimapProjection, RoomReveal, corridor_revealed, reveal_rooms, room_at};
use crate::dungeon::{CurrentFloor, Room, RoomKind, RoomStatus};
use crate::player::Player;
use crate::run::RunScoped;
use crate::sprites::UI_SCALE;

/// Taille de l'image du cadre, en pixels d'image.
const FRAME_IMAGE_SIZE: Vec2 = Vec2::new(141.0, 108.0);
/// Distance entre le bord de l'image et la zone où l'étage est dessiné, en
/// pixels d'image : l'épaisseur du cadre et un peu d'air.
const FRAME_INSET: Vec2 = Vec2::new(21.0, 17.0);
/// Marge entre le cadre et le bord de la fenêtre.
const SCREEN_MARGIN: f32 = 4.0;
/// Échelle maximale : un petit étage ne remplit pas tout le cadre avec
/// des salles énormes.
const MAX_SCALE: f32 = 0.05;
/// Taille de la tête du moine sur la minicarte.
const MARKER_SIZE: Vec2 = Vec2::new(14.0, 13.0);
/// Épaisseur du cadre doré autour de la salle du moine.
const CURRENT_ROOM_BORDER: f32 = 2.0;

/// Salle devinée, jamais visitée.
const GLIMPSED_COLOR: Color = Color::srgb(0.30, 0.29, 0.33);
/// Salle du boss devinée : on la reconnaît à sa teinte.
const GLIMPSED_BOSS_COLOR: Color = Color::srgb(0.42, 0.16, 0.17);
/// Salle visitée mais encore souillée.
const SOILED_COLOR: Color = Color::srgb(0.45, 0.43, 0.50);
/// Salle du boss visitée.
const BOSS_COLOR: Color = Color::srgb(0.70, 0.22, 0.22);
/// Salle purifiée : claire, comme son sol en jeu.
const PURIFIED_COLOR: Color = Color::srgb(0.82, 0.79, 0.70);
/// Couloir révélé.
const CORRIDOR_COLOR: Color = Color::srgb(0.55, 0.53, 0.50);
/// Cadre de la salle où se trouve le moine.
const CURRENT_ROOM_COLOR: Color = Color::srgb(0.95, 0.85, 0.45);

/// Le cadre de la minicarte, qui garde la façon de placer l'étage dedans.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct Minimap {
    projection: MinimapProjection,
}

/// La salle `index` dessinée sur la minicarte.
#[derive(Component, Debug)]
pub(super) struct MinimapRoom {
    /// Index de la salle dans le plan de l'étage.
    pub(super) index: usize,
}

/// Le couloir `index` dessiné sur la minicarte.
#[derive(Component, Debug)]
pub(super) struct MinimapCorridor {
    index: usize,
}

/// La tête du moine, là où il est.
#[derive(Component, Debug)]
pub(super) struct MinimapMarker;

/// Taille de la zone où l'étage est dessiné, en pixels d'écran.
fn drawing_size() -> Vec2 {
    (FRAME_IMAGE_SIZE - FRAME_INSET * 2.0) * UI_SCALE
}

/// Dessine la minicarte d'un nouvel étage, entièrement cachée : elle se
/// révèle au fil de l'exploration.
pub(super) fn spawn_minimap(
    mut commands: Commands,
    floor: Res<CurrentFloor>,
    images: Res<MinimapImages>,
    mut explored: ResMut<ExploredRooms>,
) {
    let floor = &floor.0;
    explored.0 = vec![false; floor.rooms.len()];
    let projection = MinimapProjection::fit(floor, drawing_size(), MAX_SCALE);
    let frame = FRAME_IMAGE_SIZE * UI_SCALE;

    commands
        .spawn((
            Minimap { projection },
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(SCREEN_MARGIN),
                right: Val::Px(SCREEN_MARGIN),
                width: Val::Px(frame.x),
                height: Val::Px(frame.y),
                ..default()
            },
            stretched(&images.frame),
        ))
        .with_children(|parent| {
            // Les couloirs d'abord : les salles se dessinent par-dessus.
            for (index, corridor) in floor.corridors.iter().enumerate() {
                parent.spawn((
                    MinimapCorridor { index },
                    placed_node(projection.rect(corridor.floor)),
                    BackgroundColor(CORRIDOR_COLOR),
                    Visibility::Hidden,
                ));
            }
            for (index, room) in floor.rooms.iter().enumerate() {
                let mut node = placed_node(projection.rect(room.floor));
                node.border = UiRect::all(Val::Px(CURRENT_ROOM_BORDER));
                node.justify_content = JustifyContent::Center;
                node.align_items = AlignItems::Center;
                parent.spawn((
                    MinimapRoom { index },
                    node,
                    BackgroundColor(GLIMPSED_COLOR),
                    BorderColor::all(Color::NONE),
                    Visibility::Hidden,
                    children![(MinimapIcon { index }, ImageNode::default())],
                ));
            }
            parent.spawn((
                MinimapMarker,
                placed_node(Rect::from_center_size(Vec2::ZERO, MARKER_SIZE)),
                stretched(&images.monk),
            ));
        });
}

/// Une image étirée à la taille de son nœud.
fn stretched(image: &Handle<Image>) -> ImageNode {
    ImageNode::new(image.clone()).with_mode(NodeImageMode::Stretch)
}

/// Un nœud d'interface posé à `rect`, en pixels depuis le coin haut gauche
/// de la zone de dessin.
fn placed_node(rect: Rect) -> Node {
    let corner = rect.min + FRAME_INSET * UI_SCALE;
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(corner.x),
        top: Val::Px(corner.y),
        width: Val::Px(rect.width()),
        height: Val::Px(rect.height()),
        ..default()
    }
}

/// Montre les salles révélées, avec leur état, et encadre celle du moine.
pub(super) fn update_minimap_rooms(
    floor: Res<CurrentFloor>,
    explored: Res<ExploredRooms>,
    players: Query<&Transform, With<Player>>,
    rooms: Query<(&Room, &RoomStatus)>,
    mut cells: Query<(
        &MinimapRoom,
        &mut Visibility,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
) {
    let floor = &floor.0;
    let reveals = reveal_rooms(floor, &explored.0);
    let current = players
        .single()
        .ok()
        .and_then(|player| room_at(floor, player.translation.truncate()));

    for (cell, mut visibility, mut background, mut border) in &mut cells {
        let (Some(&reveal), Some(layout)) = (reveals.get(cell.index), floor.rooms.get(cell.index))
        else {
            continue;
        };
        let purified = is_purified(&rooms, cell.index);
        visibility.set_if_neq(if reveal == RoomReveal::Hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        background.set_if_neq(BackgroundColor(room_color(reveal, layout.kind, purified)));
        border.set_if_neq(BorderColor::all(if current == Some(cell.index) {
            CURRENT_ROOM_COLOR
        } else {
            Color::NONE
        }));
    }
}

/// Couleur d'une salle sur la minicarte.
fn room_color(reveal: RoomReveal, kind: RoomKind, purified: bool) -> Color {
    match (reveal, kind) {
        (RoomReveal::Hidden | RoomReveal::Glimpsed, RoomKind::Boss) => GLIMPSED_BOSS_COLOR,
        (RoomReveal::Hidden | RoomReveal::Glimpsed, _) => GLIMPSED_COLOR,
        (RoomReveal::Explored, _) if purified => PURIFIED_COLOR,
        (RoomReveal::Explored, RoomKind::Boss) => BOSS_COLOR,
        (RoomReveal::Explored, _) => SOILED_COLOR,
    }
}

/// Montre les couloirs qui partent des salles explorées.
pub(super) fn update_minimap_corridors(
    floor: Res<CurrentFloor>,
    explored: Res<ExploredRooms>,
    mut cells: Query<(&MinimapCorridor, &mut Visibility)>,
) {
    for (cell, mut visibility) in &mut cells {
        let Some(corridor) = floor.0.corridors.get(cell.index) else {
            continue;
        };
        visibility.set_if_neq(if corridor_revealed(corridor, &explored.0) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Place la tête du moine sur la minicarte.
pub(super) fn move_minimap_marker(
    players: Query<&Transform, With<Player>>,
    minimaps: Query<&Minimap>,
    mut markers: Query<&mut Node, With<MinimapMarker>>,
) {
    let (Ok(player), Ok(minimap)) = (players.single(), minimaps.single()) else {
        return;
    };
    let center = minimap.projection.point(player.translation.truncate());
    let corner = center + FRAME_INSET * UI_SCALE - MARKER_SIZE / 2.0;
    let (left, top) = (Val::Px(corner.x), Val::Px(corner.y));
    for mut node in &mut markers {
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_boss_room_is_recognisable_once_glimpsed() {
        assert_eq!(
            room_color(RoomReveal::Glimpsed, RoomKind::Boss, false),
            GLIMPSED_BOSS_COLOR
        );
        assert_eq!(
            room_color(RoomReveal::Glimpsed, RoomKind::Combat, false),
            GLIMPSED_COLOR
        );
    }

    #[test]
    fn explored_rooms_brighten_once_purified() {
        assert_eq!(
            room_color(RoomReveal::Explored, RoomKind::Combat, false),
            SOILED_COLOR
        );
        assert_eq!(
            room_color(RoomReveal::Explored, RoomKind::Boss, false),
            BOSS_COLOR
        );
        assert_eq!(
            room_color(RoomReveal::Explored, RoomKind::Boss, true),
            PURIFIED_COLOR
        );
    }
}
