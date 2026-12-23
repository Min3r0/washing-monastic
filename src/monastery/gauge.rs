//! La jauge en haut de l'écran : le niveau de difficulté de la prochaine run.
//!
//! La police par défaut de Bevy n'a pas les lettres accentuées : ce texte
//! s'en passe, en attendant une vraie police.

use bevy::prelude::*;

use crate::penances::Penances;
use crate::run::RunScoped;

/// La jauge de difficulté.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct DifficultyGauge;

/// Le texte de la jauge.
#[derive(Component, Debug)]
pub(super) struct LevelText;

/// Un cran de la jauge, plein quand le niveau dépasse son rang.
#[derive(Component, Debug)]
pub(super) struct Notch(u8);

/// Distance entre la jauge et le haut de la fenêtre, en pixels.
const GAUGE_TOP: f32 = 12.0;
const PADDING: f32 = 8.0;
const CORNER_RADIUS: f32 = 6.0;
/// Un fond sombre : le texte reste lisible devant le mur et les armes.
const BACKGROUND: Color = Color::srgba(0.05, 0.03, 0.05, 0.85);
const TEXT_FONT_SIZE: f32 = 22.0;
/// Espace entre le texte et les crans, en pixels.
const TEXT_GAP: f32 = 6.0;
const NOTCH_SIZE: Vec2 = Vec2::new(22.0, 12.0);
const NOTCH_GAP: f32 = 4.0;
const NOTCH_BORDER: f32 = 2.0;
const NOTCH_BORDER_COLOR: Color = Color::srgb(0.10, 0.06, 0.06);
const EMPTY_COLOR: Color = Color::srgba(0.25, 0.22, 0.24, 0.85);
/// Du premier cran, doré, au dernier, rouge sang.
const EASY_COLOR: Srgba = Srgba::rgb(0.95, 0.85, 0.45);
const HARD_COLOR: Srgba = Srgba::rgb(0.85, 0.15, 0.10);

pub(super) fn spawn_gauge(mut commands: Commands) {
    commands
        .spawn((
            DifficultyGauge,
            // Une bande sur toute la largeur, pour centrer la jauge.
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(GAUGE_TOP),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|band| {
            band.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(TEXT_GAP),
                    padding: UiRect::all(Val::Px(PADDING)),
                    border_radius: BorderRadius::all(Val::Px(CORNER_RADIUS)),
                    ..default()
                },
                BackgroundColor(BACKGROUND),
            ))
            .with_children(fill_gauge);
        });
}

/// Le texte, et les crans en dessous.
fn fill_gauge(gauge: &mut ChildSpawnerCommands) {
    gauge.spawn((
        LevelText,
        Text::default(),
        TextFont::from_font_size(TEXT_FONT_SIZE),
    ));
    gauge
        .spawn(Node {
            column_gap: Val::Px(NOTCH_GAP),
            ..default()
        })
        .with_children(|notches| {
            for rank in 0..Penances::max_level() {
                notches.spawn(notch(rank));
            }
        });
}

fn notch(rank: u8) -> impl Bundle {
    (
        Notch(rank),
        Node {
            width: Val::Px(NOTCH_SIZE.x),
            height: Val::Px(NOTCH_SIZE.y),
            border: UiRect::all(Val::Px(NOTCH_BORDER)),
            ..default()
        },
        BorderColor::all(NOTCH_BORDER_COLOR),
        BackgroundColor(EMPTY_COLOR),
    )
}

/// Met la jauge au niveau des pénitences choisies.
pub(super) fn show_level(
    penances: Res<Penances>,
    mut texts: Query<&mut Text, With<LevelText>>,
    mut notches: Query<(&Notch, &mut BackgroundColor)>,
) {
    let level = penances.level();
    for mut text in &mut texts {
        text.set_if_neq(Text(level_text(*penances)));
    }
    for (notch, mut color) in &mut notches {
        color.set_if_neq(BackgroundColor(if notch.0 < level {
            lit_color(notch.0)
        } else {
            EMPTY_COLOR
        }));
    }
}

fn level_text(penances: Penances) -> String {
    let level = penances.level();
    let max = Penances::max_level();
    if level == 0 {
        return format!("Difficulte : 0 / {max}");
    }
    let extra = penances.extra_coins_percent();
    format!("Difficulte : {level} / {max} - deniers +{extra} %")
}

/// Couleur du cran `rank` quand il est plein.
fn lit_color(rank: u8) -> Color {
    let last = Penances::max_level().saturating_sub(1).max(1);
    EASY_COLOR
        .mix(&HARD_COLOR, f32::from(rank) / f32::from(last))
        .into()
}
