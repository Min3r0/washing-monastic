//! Les images de l'étage : dalles, pierres, mobilier, torches et barrières.

use bevy::prelude::*;

use super::decor::DecorKind;
use super::furnishing::ObstacleKind;
use super::layout::{Corridor, RoomKind};
use super::masonry::Block;
use super::rooms::RoomStatus;
use crate::sprites::{Clip, ClipLoader, EFFECTS, Pivot, SheetSource, sheet_source};

const SHEETS: SheetSource = sheet_source!("salles", "salles.json");

/// Toutes les images de l'étage, chargées une seule fois.
#[derive(Resource)]
pub(crate) struct DungeonLook {
    floors: FloorImages,
    walls: WallImages,
    furniture: Furniture,
    obstacles: ObstacleImages,
    horizontal_barrier: Barrier,
    vertical_barrier: Barrier,
    boss_gate_front: Barrier,
    boss_gate_side: Barrier,
    pub(super) carpet: Handle<Image>,
    pub(super) carpet_end: Handle<Image>,
    pub(super) torch: Clip,
    /// La porte marquée d'un sceau maléfique, d'où l'on part en run.
    pub(crate) sealed_door: Clip,
    /// La lumière qui se répand quand une salle est purifiée.
    pub(super) purification: Clip,
}

struct FloorImages {
    soiled: Handle<Image>,
    boss: Handle<Image>,
    purified: Handle<Image>,
}

struct WallImages {
    face: Handle<Image>,
    horizontal_top: Handle<Image>,
    vertical_top: Handle<Image>,
    corner: Handle<Image>,
}

struct Furniture {
    altar: Handle<Image>,
    bench: Handle<Image>,
    bones: Handle<Image>,
    pillar: Handle<Image>,
    statue: Handle<Image>,
    tomb: Handle<Image>,
    urn: Handle<Image>,
    candelabra: Clip,
    font: Clip,
}

/// Ce qui se dresse au milieu des salles.
struct ObstacleImages {
    column: Handle<Image>,
    statue: Handle<Image>,
    bench: Handle<Image>,
}

/// Ce qui ferme une porte : la barrière magique d'un combat, ou la grande
/// porte scellée du boss.
#[derive(Debug, Clone)]
pub(super) struct Barrier {
    pub(super) closed: Clip,
    /// Elle se dissipe quand la porte s'ouvre.
    pub(super) opening: Clip,
}

/// L'image d'un meuble : fixe, ou animée quand une flamme ou de l'eau y bouge.
#[derive(Debug, Clone)]
pub(super) enum DecorLook {
    Still(Handle<Image>),
    Animated(Clip),
}

impl FromWorld for DungeonLook {
    fn from_world(world: &mut World) -> Self {
        let mut loader = ClipLoader::new(world);
        let clips = loader.load(SHEETS, Pivot::Center);
        let effects = loader.load(EFFECTS, Pivot::Center);
        let image = |name: &str| loader.image(&format!("salles/{name}.png"));
        let barrier = |name: &str| Barrier {
            closed: clips.clip(name),
            opening: clips.clip(&format!("{name}-ouverture")),
        };
        let gate = |name: &str| {
            let Barrier { closed, opening } = barrier(name);
            Barrier {
                closed: closed.standing(),
                opening: opening.standing(),
            }
        };
        Self {
            floors: FloorImages {
                soiled: image("sol"),
                boss: image("sol-boss"),
                purified: image("sol-purifie"),
            },
            walls: WallImages {
                face: image("mur-face"),
                horizontal_top: image("mur-dessus-horizontal"),
                vertical_top: image("mur-dessus-vertical"),
                corner: image("mur-coin"),
            },
            furniture: Furniture {
                altar: image("decor-autel"),
                bench: image("decor-banc"),
                bones: image("decor-ossements"),
                pillar: image("decor-pilier"),
                statue: image("decor-statue"),
                tomb: image("decor-tombe"),
                urn: image("decor-urne"),
                candelabra: clips.clip("decor-candelabre").standing(),
                font: clips.clip("decor-benitier").standing(),
            },
            obstacles: ObstacleImages {
                column: image("obstacle-colonne"),
                statue: image("obstacle-statue"),
                bench: image("obstacle-banc"),
            },
            horizontal_barrier: barrier("barriere-horizontale"),
            vertical_barrier: barrier("barriere-verticale"),
            boss_gate_front: gate("porte-boss-face"),
            boss_gate_side: gate("porte-boss-cote"),
            carpet: image("tapis"),
            carpet_end: image("tapis-bout"),
            torch: clips.clip("mur-torche"),
            sealed_door: clips.clip("porte-scellee"),
            purification: effects.clip("purification"),
        }
    }
}

impl DungeonLook {
    /// Les dalles d'une salle selon son rôle et son statut.
    pub(super) fn floor(&self, kind: RoomKind, status: RoomStatus) -> &Handle<Image> {
        match (status, kind) {
            (RoomStatus::Purified, _) => &self.floors.purified,
            (_, RoomKind::Boss) => &self.floors.boss,
            _ => &self.floors.soiled,
        }
    }

    /// Les dalles des couloirs, toujours calmes.
    pub(super) fn corridor_floor(&self) -> &Handle<Image> {
        &self.floors.purified
    }

    pub(super) fn wall(&self, block: Block) -> &Handle<Image> {
        match block {
            Block::Face => &self.walls.face,
            Block::HorizontalTop => &self.walls.horizontal_top,
            Block::VerticalTop => &self.walls.vertical_top,
            Block::Corner => &self.walls.corner,
        }
    }

    /// La barrière qui remplit la porte `door`, large ou haute.
    pub(super) fn barrier(&self, door: Rect) -> &Barrier {
        if door.width() > door.height() {
            &self.horizontal_barrier
        } else {
            &self.vertical_barrier
        }
    }

    pub(super) fn obstacle(&self, kind: ObstacleKind) -> Handle<Image> {
        match kind {
            ObstacleKind::Column => self.obstacles.column.clone(),
            ObstacleKind::Statue => self.obstacles.statue.clone(),
            ObstacleKind::Bench => self.obstacles.bench.clone(),
        }
    }

    /// La grande porte du boss, posée au sol : vue de face au bout d'un
    /// couloir vertical, par la tranche au bout d'un couloir horizontal.
    pub(super) fn boss_gate(&self, corridor: &Corridor) -> &Barrier {
        if corridor.horizontal {
            &self.boss_gate_side
        } else {
            &self.boss_gate_front
        }
    }

    pub(super) fn decor(&self, kind: DecorKind) -> DecorLook {
        let furniture = &self.furniture;
        let still = |image: &Handle<Image>| DecorLook::Still(image.clone());
        match kind {
            DecorKind::Altar => still(&furniture.altar),
            DecorKind::Bench => still(&furniture.bench),
            DecorKind::Bones => still(&furniture.bones),
            DecorKind::Pillar => still(&furniture.pillar),
            DecorKind::Statue => still(&furniture.statue),
            DecorKind::Tomb => still(&furniture.tomb),
            DecorKind::Urn => still(&furniture.urn),
            DecorKind::Candelabra => DecorLook::Animated(furniture.candelabra.clone()),
            DecorKind::Font => DecorLook::Animated(furniture.font.clone()),
        }
    }
}
