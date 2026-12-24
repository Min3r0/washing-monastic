//! Donjon : un étage de 5 à 8 salles généré à partir d'une graine.
//!
//! - `layout` décide du plan (salles, tailles, couloirs) ;
//! - `encounters` place les ennemis de chaque salle ;
//! - `furnishing` pose des obstacles au milieu de certaines salles ;
//! - `masonry` découpe les murs en morceaux à dessiner ;
//! - `decor` place le mobilier et les torches ;
//! - `look` charge les images de l'étage, `visuals` les pose ;
//! - `boss_gate` dresse la grande porte scellée de la salle du boss ;
//! - `rooms` fait vivre les salles (portes qui se ferment, purification) ;
//! - `walls` empêche de traverser les murs ;
//! - `hud` affiche la graine ;
//! - `victory` annonce la fin de l'étage et ramène le moine au monastère.
//!
//! La même graine donne toujours le même étage : on peut la partager.
//! Chaque nouvelle run tire une nouvelle graine et génère un nouvel étage.

use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use bevy::transform::TransformSystems;

use crate::camera::CameraSet;
use crate::combat::CombatSet;
use crate::controls::ControlsSet;
use crate::obstacles::Obstacles;
use crate::penances::Penances;
use crate::run::RunState;

mod boss_gate;
mod decor;
mod encounters;
mod furnishing;
mod hud;
mod layout;
mod look;
mod masonry;
mod rooms;
mod victory;
mod visuals;
mod walls;

pub use boss_gate::BossGate;
pub(crate) use decor::{DecorKind, DecorSpot};
pub use encounters::EnemySpawn;
pub use furnishing::{ObstacleKind, ObstacleSpot};
pub use hud::SeedLabel;
pub use layout::{Corridor, FloorLayout, RoomKind, RoomLayout};
pub(crate) use look::DungeonLook;
pub(crate) use masonry::FACE_HEIGHT;
pub use rooms::{CurrentFloor, Room, RoomStatus};
pub use victory::FloorPurifiedBanner;
pub use visuals::Door;
pub(crate) use visuals::{TORCH_Z, spawn_carpet, spawn_decor_spot, spawn_hall};
pub use walls::WalkableArea;

/// Génère l'étage au début de chaque run et gère les salles, les portes et les murs.
pub struct DungeonPlugin;

impl Plugin for DungeonPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FloorSeed>()
            .init_resource::<WalkableArea>()
            .init_resource::<Obstacles>()
            .init_resource::<Penances>()
            .init_resource::<look::DungeonLook>()
            .insert_resource(ClearColor(visuals::VOID_COLOR))
            .add_systems(
                OnEnter(RunState::Playing),
                (
                    generate_floor,
                    (
                        visuals::spawn_floor_visuals,
                        visuals::spawn_decor,
                        visuals::spawn_obstacles,
                        boss_gate::spawn_boss_gate,
                        hud::spawn_seed_label,
                    ),
                )
                    .chain(),
            )
            .add_systems(OnEnter(RunState::Monastery), forget_floor)
            .add_systems(OnExit(RunState::Playing), draw_new_seed)
            .add_systems(
                Update,
                (
                    (
                        walls::stop_projectiles_at_walls,
                        walls::bounce_patens_off_walls,
                    )
                        .in_set(CombatSet::ResolveHits),
                    walls::stop_beams_at_walls.in_set(CombatSet::MoveProjectiles),
                    // La purification passe avant l'arrivée des ennemis : une
                    // salle qui vient d'être remplie n'est jamais jugée vide.
                    (
                        rooms::purify_cleared_rooms,
                        rooms::unseal_boss_room,
                        rooms::close_room_on_entry,
                        rooms::spawn_room_enemies,
                        (
                            rooms::update_walkable_area,
                            visuals::update_room_visuals,
                            boss_gate::open_boss_gate,
                            victory::announce_floor_purified,
                        ),
                    )
                        .chain()
                        .run_if(resource_exists::<CurrentFloor>)
                        .after(CombatSet::Cleanup),
                    victory::leave_purified_floor
                        .after(ControlsSet)
                        .run_if(in_state(RunState::Playing)),
                ),
            )
            .add_systems(
                PostUpdate,
                (walls::keep_bodies_on_floor, walls::remove_hazards_in_walls)
                    .before(CameraSet)
                    .before(TransformSystems::Propagate),
            );
    }
}

/// La graine de l'étage : un nombre qui décide de tout le plan.
///
/// Tirée au hasard au lancement, sauf si on en donne une :
/// `cargo run -- 123456` rejoue l'étage de la graine 123456.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct FloorSeed(pub u64);

/// Les graines tirées au hasard ont au plus 6 chiffres : faciles à partager.
const RANDOM_SEED_LIMIT: u64 = 1_000_000;

impl Default for FloorSeed {
    /// Une graine au hasard, tirée de l'heure actuelle.
    fn default() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let seed = u64::try_from(nanos % u128::from(RANDOM_SEED_LIMIT)).unwrap_or(0);
        Self(seed)
    }
}

impl FloorSeed {
    /// La graine donnée en premier argument de la ligne de commande, s'il y en a une.
    ///
    /// `args` sont les arguments sans le nom du programme. Un argument qui
    /// n'est pas un nombre est ignoré : la graine est alors tirée au hasard
    /// (et affichée à l'écran, comme toujours).
    #[must_use]
    pub fn from_args(mut args: impl Iterator<Item = String>) -> Option<Self> {
        args.next()?.trim().parse().ok().map(Self)
    }
}

/// La run est finie : tire une nouvelle graine, donc un nouvel étage, pour la
/// prochaine.
fn draw_new_seed(mut commands: Commands) {
    commands.insert_resource(FloorSeed::default());
}

/// Le moine est rentré : il n'y a plus d'étage en cours, ni d'obstacles.
fn forget_floor(mut commands: Commands) {
    commands.insert_resource(Obstacles::default());
    commands.remove_resource::<CurrentFloor>();
}

/// Génère le plan de l'étage à partir de la graine, avec les ennemis en plus
/// dus aux pénitences.
fn generate_floor(mut commands: Commands, seed: Res<FloorSeed>, penances: Res<Penances>) {
    let mut layout = FloorLayout::generate(seed.0);
    layout.reinforce(seed.0, penances.extra_enemies());
    info!(
        "Étage de la graine {} : {} salles",
        seed.0,
        layout.rooms.len()
    );
    let spots = layout.rooms.iter().flat_map(|room| &room.obstacles);
    commands.insert_resource(furnishing::solids(spots));
    commands.insert_resource(CurrentFloor(layout));
}

#[cfg(test)]
mod tests;
