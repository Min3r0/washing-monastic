//! L'arbre d'amélioration de l'arme devant le moine : ses deux branches côte
//! à côte, au-dessus du panneau du bas.
//!
//! Comme dans `panel`, les textes sont sans accent en attendant une vraie
//! police.

use bevy::prelude::*;

use super::stations::{NearbyStation, Station};
use crate::coins::Purse;
use crate::combat::{BRANCHES, MAX_LEVEL, Upgrade, WeaponUpgrades};
use crate::controls::InputDevice;
use crate::run::RunScoped;

/// Le panneau de l'arbre, caché loin des armes.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub(super) struct TreePanel;

/// Une ligne de texte de la branche numéro `branch`.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct BranchText {
    branch: usize,
    line: BranchLine,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BranchLine {
    Name,
    Current,
    Next,
    Price,
}

/// La case du niveau `level` (à partir de 1) de la branche numéro `branch`,
/// dorée une fois achetée.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct LevelPip {
    branch: usize,
    level: u8,
}

/// Ce que dit le panneau d'une branche.
#[derive(Debug, PartialEq, Eq)]
struct BranchDescription {
    name: String,
    current: String,
    next: String,
    price: String,
    /// Le prochain niveau existe et le joueur peut le payer.
    is_affordable: bool,
}

/// Distance entre l'arbre et le bas de la fenêtre, en pixels : au-dessus du
/// panneau du bas.
const TREE_BOTTOM: f32 = 142.0;
const COLUMN_WIDTH: f32 = 262.0;
const COLUMN_GAP: f32 = 16.0;
const PANEL_PADDING: f32 = 10.0;
const PANEL_BORDER: f32 = 2.0;
const PANEL_CORNER_RADIUS: f32 = 6.0;
const LINE_GAP: f32 = 4.0;
const PIP_SIZE: Vec2 = Vec2::new(34.0, 10.0);
const PIP_BORDER: f32 = 2.0;
const PIP_GAP: f32 = 6.0;
const NAME_FONT_SIZE: f32 = 18.0;
const TEXT_FONT_SIZE: f32 = 14.0;
const BACKGROUND: Color = Color::srgba(0.05, 0.03, 0.05, 0.85);
/// Le doré du cadre, des noms et des niveaux achetés.
const GOLD: Color = Color::srgb(0.95, 0.85, 0.45);
const EMPTY_PIP: Color = Color::srgb(0.18, 0.14, 0.16);
const CURRENT_COLOR: Color = Color::srgb(0.70, 0.67, 0.62);
const NEXT_COLOR: Color = Color::srgb(0.90, 0.88, 0.84);
/// Le prix quand les deniers manquent, ou quand il n'y a plus rien à acheter.
const UNAVAILABLE_COLOR: Color = Color::srgb(0.75, 0.45, 0.40);

pub(super) fn spawn_tree_panel(mut commands: Commands) {
    commands
        .spawn((
            TreePanel,
            Visibility::Hidden,
            // Une bande sur toute la largeur, pour centrer le panneau.
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(TREE_BOTTOM),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|strip| {
            strip
                .spawn((
                    Node {
                        column_gap: Val::Px(COLUMN_GAP),
                        padding: UiRect::all(Val::Px(PANEL_PADDING)),
                        border: UiRect::all(Val::Px(PANEL_BORDER)),
                        border_radius: BorderRadius::all(Val::Px(PANEL_CORNER_RADIUS)),
                        ..default()
                    },
                    BackgroundColor(BACKGROUND),
                    BorderColor::all(GOLD),
                ))
                .with_children(|panel| {
                    for branch in 0..BRANCHES {
                        spawn_branch(panel, branch);
                    }
                });
        });
}

/// La colonne de la branche numéro `branch`.
fn spawn_branch(panel: &mut ChildSpawnerCommands, branch: usize) {
    let text = |line: BranchLine, size: f32, color: Color| {
        (
            BranchText { branch, line },
            Text::default(),
            TextFont::from_font_size(size),
            TextColor(color),
            TextLayout::justify(Justify::Center),
        )
    };
    panel
        .spawn(Node {
            width: Val::Px(COLUMN_WIDTH),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(LINE_GAP),
            ..default()
        })
        .with_children(|column| {
            column.spawn(text(BranchLine::Name, NAME_FONT_SIZE, GOLD));
            column
                .spawn(Node {
                    column_gap: Val::Px(PIP_GAP),
                    ..default()
                })
                .with_children(|pips| {
                    for level in 1..=MAX_LEVEL {
                        pips.spawn(level_pip(LevelPip { branch, level }));
                    }
                });
            column.spawn(text(BranchLine::Current, TEXT_FONT_SIZE, CURRENT_COLOR));
            column.spawn(text(BranchLine::Next, TEXT_FONT_SIZE, NEXT_COLOR));
            column.spawn(text(BranchLine::Price, TEXT_FONT_SIZE, GOLD));
        });
}

fn level_pip(pip: LevelPip) -> impl Bundle {
    (
        pip,
        Node {
            width: Val::Px(PIP_SIZE.x),
            height: Val::Px(PIP_SIZE.y),
            border: UiRect::all(Val::Px(PIP_BORDER)),
            ..default()
        },
        BackgroundColor(EMPTY_PIP),
        BorderColor::all(GOLD),
    )
}

/// Les branches de l'arme devant le moine, s'il est devant un socle.
fn nearby_branches(nearby: NearbyStation) -> Option<[Upgrade; BRANCHES]> {
    match nearby.0 {
        Some(Station::Weapon(weapon)) => Some(Upgrade::of(weapon)),
        _ => None,
    }
}

/// Ne montre l'arbre que devant une arme.
pub(super) fn show_nearby_tree(
    nearby: Res<NearbyStation>,
    mut panels: Query<&mut Visibility, With<TreePanel>>,
) {
    let wanted = match nearby_branches(*nearby) {
        Some(_) => Visibility::Inherited,
        None => Visibility::Hidden,
    };
    for mut visibility in &mut panels {
        visibility.set_if_neq(wanted);
    }
}

/// Dore les niveaux achetés.
pub(super) fn light_bought_levels(
    nearby: Res<NearbyStation>,
    upgrades: Res<WeaponUpgrades>,
    mut pips: Query<(&LevelPip, &mut BackgroundColor)>,
) {
    let Some(branches) = nearby_branches(*nearby) else {
        return;
    };
    for (pip, mut color) in &mut pips {
        let is_bought = upgrades.level(branches[pip.branch]) >= pip.level;
        color.set_if_neq(BackgroundColor(if is_bought { GOLD } else { EMPTY_PIP }));
    }
}

/// Écrit ce que fait chaque branche et ce que coûte son prochain niveau.
pub(super) fn describe_branches(
    nearby: Res<NearbyStation>,
    upgrades: Res<WeaponUpgrades>,
    purse: Res<Purse>,
    device: Res<InputDevice>,
    mut texts: Query<(&BranchText, &mut Text, &mut TextColor)>,
) {
    let Some(branches) = nearby_branches(*nearby) else {
        return;
    };
    let descriptions: [_; BRANCHES] = std::array::from_fn(|branch| {
        let key = device.prayer_key(branch);
        describe(key, branches[branch], &upgrades, *purse)
    });
    for (BranchText { branch, line }, mut text, mut color) in &mut texts {
        let description = &descriptions[*branch];
        let wanted = match line {
            BranchLine::Name => &description.name,
            BranchLine::Current => &description.current,
            BranchLine::Next => &description.next,
            BranchLine::Price => &description.price,
        };
        if text.0 != *wanted {
            text.0.clone_from(wanted);
        }
        if *line == BranchLine::Price {
            color.set_if_neq(TextColor(if description.is_affordable {
                GOLD
            } else {
                UNAVAILABLE_COLOR
            }));
        }
    }
}

/// Décrit une branche, achetée avec la touche `key`.
fn describe(
    key: &str,
    upgrade: Upgrade,
    upgrades: &WeaponUpgrades,
    purse: Purse,
) -> BranchDescription {
    let level = upgrades.level(upgrade);
    let name = upgrade.label().to_owned();
    let current = format!("Actuel : {}", upgrade.effect(level));
    let Some(price) = upgrades.next_price(upgrade) else {
        return BranchDescription {
            name,
            current,
            next: "Niveau maximum".into(),
            price: String::new(),
            is_affordable: false,
        };
    };
    let missing = price.saturating_sub(purse.coins());
    BranchDescription {
        name,
        current,
        next: format!("Suivant : {}", upgrade.effect(level + 1)),
        price: if missing == 0 {
            format!("{key} : acheter, {price} deniers")
        } else {
            format!("{price} deniers, il t'en manque {missing}")
        },
        is_affordable: missing == 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::upgraded;

    #[test]
    fn it_tells_what_is_missing() {
        let upgrades = WeaponUpgrades::default();
        let price = upgrades.next_price(Upgrade::HostFan).unwrap_or(0);
        let describe = |coins| describe("A", Upgrade::HostFan, &upgrades, Purse::new(coins));
        assert!(describe(price).is_affordable);
        let poor = describe(price - 4);
        assert!(!poor.is_affordable);
        assert!(poor.price.ends_with("manque 4"), "{}", poor.price);
    }

    /// Au-delà, le texte passe à la ligne.
    const LONGEST_LINE: usize = 31;

    #[test]
    fn every_text_is_short_and_without_accents() {
        for upgrade in Upgrade::ALL {
            for level in 0..=MAX_LEVEL {
                let upgrades = upgraded(upgrade, level);
                for coins in [0, 1000] {
                    let description = describe("RB", upgrade, &upgrades, Purse::new(coins));
                    for text in [
                        description.name,
                        description.current,
                        description.next,
                        description.price,
                    ] {
                        assert!(text.is_ascii() && text.len() <= LONGEST_LINE, "{text}");
                    }
                }
            }
        }
    }
}
