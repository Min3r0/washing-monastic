//! Curseur de la souris : un viseur doré à la place de la flèche.

use bevy::prelude::*;
use bevy::window::{CursorIcon, CustomCursor, CustomCursorImage, PrimaryWindow};

/// Remplace le curseur de la fenêtre par le viseur.
pub struct CursorPlugin;

impl Plugin for CursorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_crosshair).add_systems(
            Update,
            show_crosshair.run_if(resource_exists::<PendingCrosshair>),
        );
    }
}

/// L'image du viseur.
const CROSSHAIR_IMAGE: &str = "sprites/ath/viseur.png";
/// Le pixel de l'image qui vise : son centre.
const CROSSHAIR_HOTSPOT: (u16, u16) = (20, 20);

/// L'image du viseur, tant qu'elle n'est pas encore à l'écran.
#[derive(Resource)]
struct PendingCrosshair(Handle<Image>);

fn load_crosshair(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(PendingCrosshair(asset_server.load(CROSSHAIR_IMAGE)));
}

/// Pose le viseur sur la fenêtre dès que son image est chargée.
fn show_crosshair(
    mut commands: Commands,
    crosshair: Res<PendingCrosshair>,
    images: Res<Assets<Image>>,
    windows: Query<Entity, With<PrimaryWindow>>,
) {
    if !images.contains(&crosshair.0) {
        return;
    }
    for window in &windows {
        commands
            .entity(window)
            .insert(CursorIcon::Custom(CustomCursor::Image(CustomCursorImage {
                handle: crosshair.0.clone(),
                hotspot: CROSSHAIR_HOTSPOT,
                ..default()
            })));
    }
    commands.remove_resource::<PendingCrosshair>();
}
