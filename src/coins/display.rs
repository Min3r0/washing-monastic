//! La bourse, sous la barre de vie : une pièce et le nombre de deniers. Elle
//! reste affichée au monastère.

use bevy::prelude::*;

use super::Purse;
use super::drops::CoinClips;

/// Affiche le contenu de la bourse.
pub(super) struct DisplayPlugin;

impl Plugin for DisplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_purse).add_systems(
            // Après `Update` : ce qui vient d'être ramassé compte tout de suite.
            PostUpdate,
            update_purse_label.run_if(resource_changed::<Purse>),
        );
    }
}

/// Le nombre de deniers affiché.
#[derive(Component, Debug)]
pub struct PurseLabel;

/// Distance entre le haut de la fenêtre et la bourse, juste sous la barre de
/// vie, en pixels.
const PURSE_TOP: f32 = 122.0;
const PURSE_LEFT: f32 = 12.0;
/// Espace entre la pièce et le nombre, en pixels.
const ICON_GAP: f32 = 6.0;
const FONT_SIZE: f32 = 24.0;
/// Doré du nombre.
const LABEL_COLOR: Color = Color::srgb(0.95, 0.85, 0.45);

/// Fond sombre : le nombre reste lisible devant les meubles du monastère.
const BACKDROP: Color = Color::srgba(0.07, 0.05, 0.06, 0.75);
/// Espace entre la bourse et les bords de son fond, en pixels.
const PADDING: f32 = 4.0;
const CORNER_RADIUS: f32 = 6.0;

/// Crée l'affichage une fois pour toutes : la bourse suit toutes les runs.
fn spawn_purse(mut commands: Commands, clips: Res<CoinClips>) {
    commands.spawn((
        BackgroundColor(BACKDROP),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(PURSE_TOP),
            left: Val::Px(PURSE_LEFT),
            align_items: AlignItems::Center,
            column_gap: Val::Px(ICON_GAP),
            padding: UiRect::new(
                Val::Px(PADDING),
                Val::Px(PADDING * 2.0),
                Val::Px(PADDING),
                Val::Px(PADDING),
            ),
            border_radius: BorderRadius::all(Val::Px(CORNER_RADIUS)),
            ..default()
        },
        children![
            clips.single.ui_node(),
            (
                PurseLabel,
                Text::new("0"),
                TextFont::from_font_size(FONT_SIZE),
                TextColor(LABEL_COLOR),
            ),
        ],
    ));
}

fn update_purse_label(purse: Res<Purse>, mut labels: Query<&mut Text, With<PurseLabel>>) {
    for mut label in &mut labels {
        label.0 = purse.coins().to_string();
    }
}
