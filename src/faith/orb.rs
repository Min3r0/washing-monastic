//! Orbe de foi, en bas à gauche de l'écran : elle se remplit d'or à mesure
//! que le moine gagne de la foi, et le nombre exact s'affiche au centre.

use bevy::prelude::*;

use super::{Faith, FaithSet};
use crate::sprites::{Clip, ClipLoader, Pivot, UI_SHEETS};

/// Affiche la réserve de foi du moine.
pub(super) struct OrbPlugin;

impl Plugin for OrbPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OrbGauge>()
            .add_systems(Startup, spawn_faith_orb)
            .add_systems(Update, update_faith_orb.after(FaithSet::Gain));
    }
}

/// L'orbe : son image suit la foi du moine.
#[derive(Component, Debug)]
pub struct FaithOrb;

/// Le nombre affiché au centre de l'orbe.
#[derive(Component, Debug)]
struct FaithLabel;

/// Les images de l'orbe, de pleine à vide.
#[derive(Resource)]
struct OrbGauge(Clip);

impl FromWorld for OrbGauge {
    fn from_world(world: &mut World) -> Self {
        let sheets = ClipLoader::new(world).load(UI_SHEETS, Pivot::Center);
        Self(sheets.clip("orbe-de-foi"))
    }
}

/// Marge entre l'orbe et les bords de la fenêtre, en pixels.
const SCREEN_MARGIN: f32 = 12.0;
/// La croix au sommet décale la boule vers le bas : le nombre la suit.
const CROSS_HEIGHT: f32 = 16.0;
const LABEL_FONT_SIZE: f32 = 24.0;
/// Fond sombre du nombre : il reste lisible sur l'or comme sur le noir.
const LABEL_BACKDROP: Color = Color::srgba(0.07, 0.05, 0.06, 0.75);
/// Espace entre le nombre et les bords de son fond, en pixels.
const LABEL_PADDING: f32 = 6.0;
const LABEL_CORNER_RADIUS: f32 = 6.0;

/// Crée l'orbe une fois pour toutes : elle suit le moine de chaque run.
fn spawn_faith_orb(mut commands: Commands, gauge: Res<OrbGauge>) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(SCREEN_MARGIN),
            left: Val::Px(SCREEN_MARGIN),
            ..default()
        },
        children![(FaithOrb, gauge.0.ui_node()), centered_label()],
    ));
}

/// Le nombre, au milieu de la boule de verre.
fn centered_label() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            padding: UiRect::top(Val::Px(CROSS_HEIGHT)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        children![(
            FaithLabel,
            Text::new("0"),
            TextFont::from_font_size(LABEL_FONT_SIZE),
            BackgroundColor(LABEL_BACKDROP),
            Node {
                padding: UiRect::horizontal(Val::Px(LABEL_PADDING)),
                border_radius: BorderRadius::all(Val::Px(LABEL_CORNER_RADIUS)),
                ..default()
            },
        )],
    )
}

/// Met l'orbe à jour quand la foi change (ou qu'un nouveau moine apparaît,
/// ce qui compte aussi comme un changement pour Bevy).
fn update_faith_orb(
    gauge: Res<OrbGauge>,
    monks: Query<&Faith, Changed<Faith>>,
    mut orbs: Query<&mut ImageNode, With<FaithOrb>>,
    mut labels: Query<&mut Text, With<FaithLabel>>,
) {
    let Some(faith) = monks.iter().next() else {
        return;
    };
    for mut orb in &mut orbs {
        gauge.0.show_gauge(&mut orb, faith.fraction());
    }
    for mut label in &mut labels {
        label.0 = faith.current().to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprites::init_sprite_assets;

    #[test]
    fn the_orb_follows_the_faith_of_the_monk() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        init_sprite_assets(&mut app);
        app.add_plugins(OrbPlugin);
        let mut faith = Faith::new(100);
        faith.gain(50);
        app.world_mut().spawn(faith);

        app.update();

        let world = app.world_mut();
        let levels: Vec<Option<usize>> = world
            .query_filtered::<&ImageNode, With<FaithOrb>>()
            .iter(world)
            .map(|image| image.texture_atlas.as_ref().map(|atlas| atlas.index))
            .collect();
        assert_eq!(levels, vec![Some(4)], "à moitié pleine : l'image du milieu");
        let labels: Vec<String> = world
            .query_filtered::<&Text, With<FaithLabel>>()
            .iter(world)
            .map(|text| text.0.clone())
            .collect();
        assert_eq!(labels, vec!["50"]);
    }
}
