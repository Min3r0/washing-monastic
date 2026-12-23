//! Le grade du moine à l'écran, au monastère : en haut à droite, son titre et
//! le chemin vers le suivant ; au milieu, une annonce quand il monte en grade.
//!
//! La police par défaut de Bevy n'a pas les lettres accentuées : ces textes
//! s'en passent, en attendant une vraie police.

use bevy::prelude::*;

use super::{Career, MonkStats, Rank};
use crate::combat::CombatSet;
use crate::run::{RunScoped, RunState};

/// Affiche le grade et annonce les promotions.
pub(super) struct DisplayPlugin;

impl Plugin for DisplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, remember_first_rank)
            .add_systems(
                OnEnter(RunState::Monastery),
                (
                    spawn_rank_panel,
                    announce_promotion.run_if(resource_exists::<KnownRank>),
                ),
            )
            .add_systems(
                Update,
                (
                    // Après les choix du joueur devant les autels.
                    write_rank_panel.after(CombatSet::Tick),
                    fade_banners,
                )
                    .run_if(in_state(RunState::Monastery)),
            );
    }
}

/// Le dernier grade que le joueur a vu : s'il change, on l'annonce.
#[derive(Resource, Debug)]
struct KnownRank(Rank);

/// Le panneau du grade.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct RankPanel;

/// Une ligne du panneau.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum PanelLine {
    Title,
    Progress,
}

/// L'annonce d'une promotion.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct PromotionBanner {
    /// Temps restant avant qu'elle disparaisse, en secondes.
    remaining: f32,
}

/// Distance entre le panneau et les bords de la fenêtre, en pixels.
const PANEL_MARGIN: f32 = 12.0;
const PANEL_PADDING: f32 = 8.0;
const CORNER_RADIUS: f32 = 6.0;
const TITLE_FONT_SIZE: f32 = 22.0;
const TEXT_FONT_SIZE: f32 = 15.0;
const BACKDROP: Color = Color::srgba(0.07, 0.05, 0.06, 0.75);
const GOLD: Color = Color::srgb(0.95, 0.85, 0.45);
const TEXT_COLOR: Color = Color::srgb(0.90, 0.88, 0.84);

/// Durée de l'annonce, en secondes.
const BANNER_SECONDS: f32 = 5.0;
/// Hauteur de l'annonce, en pourcentage de la fenêtre depuis le haut.
const BANNER_TOP_PERCENT: f32 = 30.0;
const BANNER_TITLE_FONT_SIZE: f32 = 36.0;
const BANNER_HINT_FONT_SIZE: f32 = 20.0;
const BANNER_PADDING: f32 = 16.0;
const BANNER_GAP: f32 = 8.0;

/// Le grade retrouvé dans la sauvegarde n'est pas une nouveauté.
fn remember_first_rank(mut commands: Commands, career: Res<Career>) {
    commands.insert_resource(KnownRank(career.rank()));
}

fn spawn_rank_panel(mut commands: Commands) {
    let line = |line: PanelLine, size: f32, color: Color| {
        (
            line,
            Text::default(),
            TextFont::from_font_size(size),
            TextColor(color),
        )
    };
    commands.spawn((
        RankPanel,
        BackgroundColor(BACKDROP),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(PANEL_MARGIN),
            right: Val::Px(PANEL_MARGIN),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexEnd,
            padding: UiRect::all(Val::Px(PANEL_PADDING)),
            border_radius: BorderRadius::all(Val::Px(CORNER_RADIUS)),
            ..default()
        },
        children![
            line(PanelLine::Title, TITLE_FONT_SIZE, GOLD),
            line(PanelLine::Progress, TEXT_FONT_SIZE, TEXT_COLOR),
        ],
    ));
}

fn write_rank_panel(
    career: Res<Career>,
    stats: Res<MonkStats>,
    mut lines: Query<(&PanelLine, &mut Text)>,
) {
    for (line, mut text) in &mut lines {
        let wanted = match line {
            PanelLine::Title => title(*career, *stats),
            PanelLine::Progress => progress(*career),
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
}

fn title(career: Career, stats: MonkStats) -> String {
    let rank = career.rank().label();
    match stats.points_left(career) {
        0 => rank.into(),
        1 => format!("{rank} - 1 point a placer"),
        points => format!("{rank} - {points} points a placer"),
    }
}

fn progress(career: Career) -> String {
    let merits = career.merits();
    match career.rank().next() {
        Some(next) => format!(
            "Merites : {merits} / {} pour {}",
            next.required_merits(),
            next.label()
        ),
        None => format!("Merites : {merits}"),
    }
}

/// Félicite le moine qui rentre avec un nouveau grade.
fn announce_promotion(
    mut commands: Commands,
    career: Res<Career>,
    stats: Res<MonkStats>,
    mut known: ResMut<KnownRank>,
) {
    let rank = career.rank();
    if rank <= known.0 {
        return;
    }
    known.0 = rank;
    info!("Le moine monte en grade : {}", rank.label());
    let points = stats.points_left(*career);
    commands.spawn((
        PromotionBanner {
            remaining: BANNER_SECONDS,
        },
        // Une bande sur toute la largeur, pour centrer l'annonce.
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(BANNER_TOP_PERCENT),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            BackgroundColor(BACKDROP),
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(BANNER_GAP),
                padding: UiRect::all(Val::Px(BANNER_PADDING)),
                border_radius: BorderRadius::all(Val::Px(CORNER_RADIUS)),
                ..default()
            },
            children![
                (
                    Text::new(format!("Nouveau grade : {}", rank.label())),
                    TextFont::from_font_size(BANNER_TITLE_FONT_SIZE),
                    TextColor(GOLD),
                ),
                (
                    Text::new(format!(
                        "{points} points a placer devant les autels, en bas a droite"
                    )),
                    TextFont::from_font_size(BANNER_HINT_FONT_SIZE),
                    TextColor(TEXT_COLOR),
                ),
            ],
        )],
    ));
}

fn fade_banners(
    mut commands: Commands,
    time: Res<Time>,
    mut banners: Query<(Entity, &mut PromotionBanner)>,
) {
    for (entity, mut banner) in &mut banners {
        banner.remaining -= time.delta_secs();
        if banner.remaining <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}
