//! Barre de vie du moine, en haut à gauche, sous la graine de l'étage, avec le
//! nombre exact : la stat « Vie » donne plus de points que la barre n'a de crans.

use bevy::prelude::*;

use super::Player;
use crate::combat::Health;
use crate::sprites::{Clip, ClipLoader, Pivot, UI_SHEETS};

/// La barre de vie : son image suit la vie du moine.
#[derive(Component, Debug)]
pub struct HealthBar;

/// Le nombre de points de vie, sur la barre.
#[derive(Component, Debug)]
pub(super) struct HealthLabel;

/// Les images de la jauge, de pleine à vide.
#[derive(Resource)]
pub(super) struct HealthGauge(Clip);

impl FromWorld for HealthGauge {
    fn from_world(world: &mut World) -> Self {
        let sheets = ClipLoader::new(world).load(UI_SHEETS, Pivot::Center);
        Self(sheets.clip("barre-de-vie"))
    }
}

/// Distance entre le haut de la fenêtre et la barre (sous la graine), en pixels.
const BAR_TOP: f32 = 36.0;
/// Marge à gauche, alignée sur le texte de la graine.
const BAR_LEFT: f32 = 12.0;

const LABEL_FONT_SIZE: f32 = 16.0;
/// Place du nombre dans l'image, en pixels : au milieu de la partie rouge,
/// à droite de la croix.
const LABEL_LEFT: f32 = 62.0;

/// Crée la barre une fois pour toutes : elle suit le moine de chaque run.
pub(super) fn spawn_health_bar(mut commands: Commands, gauge: Res<HealthGauge>) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(BAR_TOP),
            left: Val::Px(BAR_LEFT),
            ..default()
        },
        children![(HealthBar, gauge.0.ui_node()), centered_label()],
    ));
}

fn centered_label() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(LABEL_LEFT),
            right: Val::ZERO,
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        children![(
            HealthLabel,
            Text::default(),
            TextFont::from_font_size(LABEL_FONT_SIZE),
            TextShadow::default(),
        )],
    )
}

/// Met la barre à jour quand la vie du moine change (ou qu'un nouveau moine
/// apparaît, ce qui compte aussi comme un changement pour Bevy).
pub(super) fn update_health_bar(
    gauge: Res<HealthGauge>,
    players: Query<&Health, (With<Player>, Changed<Health>)>,
    mut bars: Query<&mut ImageNode, With<HealthBar>>,
    mut labels: Query<&mut Text, With<HealthLabel>>,
) {
    let Some(health) = players.iter().next() else {
        return;
    };
    for mut bar in &mut bars {
        gauge.0.show_gauge(&mut bar, health.fraction());
    }
    for mut label in &mut labels {
        // Arrondi au-dessus : on ne lit 0 que si le moine est mort.
        label.0 = format!("{} / {}", health.current().ceil(), health.max());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprites::init_sprite_assets;

    #[test]
    fn bar_follows_the_monk_health() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        init_sprite_assets(&mut app);
        app.init_resource::<HealthGauge>()
            .add_systems(Startup, spawn_health_bar)
            .add_systems(Update, update_health_bar);
        let mut health = Health::new(6.0);
        health.take_damage(2.0);
        app.world_mut().spawn((Player, health));

        app.update();

        let world = app.world_mut();
        let levels: Vec<Option<usize>> = world
            .query_filtered::<&ImageNode, With<HealthBar>>()
            .iter(world)
            .map(|image| image.texture_atlas.as_ref().map(|atlas| atlas.index))
            .collect();
        assert_eq!(
            levels,
            vec![Some(2)],
            "deux points de vie perdus, deux crans"
        );
    }
}
