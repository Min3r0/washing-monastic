//! Les pièces au sol : elles jaillissent d'un ennemi vaincu, retombent autour
//! de lui, et attendent que le moine passe à côté. Elles volent alors vers lui.
//!
//! Celles qui restent au sol quand le moine tombe sont perdues. Quand il
//! rentre vainqueur, il les emporte toutes.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::{CoinReward, Purse};
use crate::combat::{CombatSet, Health};
use crate::dungeon::WalkableArea;
use crate::obstacles::Obstacles;
use crate::penances::Penances;
use crate::player::{PLAYER_BODY_HEIGHT, Player};
use crate::ranks::{Luck, MonkStats};
use crate::run::{RunScoped, RunState};
use crate::sprites::{
    Clip, ClipLoader, DepthSorted, Pivot, SheetSource, SpriteAnimation, sheet_source,
};

/// Fait tomber les pièces et les amène au moine.
pub(super) struct DropsPlugin;

impl Plugin for DropsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CoinClips>()
            .init_resource::<WalkableArea>()
            .init_resource::<Obstacles>()
            .init_resource::<MonkStats>()
            .init_resource::<Luck>()
            .add_systems(
                Update,
                (move_coins, drop_coins)
                    .chain()
                    // Entre les coups et le retrait des morts : on voit encore
                    // qui tombe.
                    .after(CombatSet::ResolveHits)
                    .before(CombatSet::Cleanup),
            )
            .add_systems(
                OnExit(RunState::Playing),
                // L'état a déjà changé : on sait si le moine rentre vainqueur.
                gather_remaining_coins.run_if(in_state(RunState::Monastery)),
            );
    }
}

/// Une pièce, ou un tas de pièces, à ramasser.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(RunScoped)]
pub struct Coin {
    /// Deniers que gagne le moine en la ramassant.
    value: u32,
    motion: Motion,
}

/// Ce que fait une pièce.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Motion {
    /// Elle retombe, de `from` vers `to`, depuis `age` secondes.
    Falling { from: Vec2, to: Vec2, age: f32 },
    /// Elle attend au sol.
    Resting,
    /// Elle vole vers le moine depuis `age` secondes.
    Attracted { age: f32 },
}

/// Valeur d'un tas : les grosses récompenses tiennent en peu d'objets.
const PILE_VALUE: u32 = 10;
/// Durée de la chute, en secondes, et hauteur du bond, en pixels.
const FALL_SECONDS: f32 = 0.4;
const FALL_HEIGHT: f32 = 34.0;
/// Distance entre l'ennemi vaincu et l'endroit où tombent ses pièces.
const SCATTER_DISTANCE: f32 = 26.0;
/// Distance entre le milieu d'une pièce et le sol, en pixels.
const HALF_HEIGHT: f32 = 10.0;
/// Les pièces tombent au moins à cette distance des murs : celui du bas ne
/// les cache pas.
const WALL_MARGIN: f32 = 24.0;
/// Une pièce à cette distance des pieds du moine vole vers lui, en pixels.
const ATTRACTION_DISTANCE: f32 = 90.0;
/// Accélération vers le moine, en pixels par seconde au carré : elle finit
/// toujours par le rattraper.
const ATTRACTION: f32 = 2000.0;
/// Le moine empoche la pièce à cette distance de son centre, en pixels.
const PICK_UP_DISTANCE: f32 = 16.0;

const SHEETS: SheetSource = sheet_source!("objets", "objets.json");

/// Les images des deniers.
#[derive(Resource)]
pub(super) struct CoinClips {
    pub(super) single: Clip,
    pile: Clip,
}

impl FromWorld for CoinClips {
    fn from_world(world: &mut World) -> Self {
        let objects = ClipLoader::new(world).load(SHEETS, Pivot::Center);
        Self {
            single: objects.clip("denier"),
            pile: objects.clip("deniers-tas"),
        }
    }
}

/// Partage `reward` deniers en tas et en pièces seules.
fn split_reward(reward: u32) -> impl ExactSizeIterator<Item = u32> {
    let piles = (reward / PILE_VALUE) as usize;
    let singles = (reward % PILE_VALUE) as usize;
    let mut values = vec![PILE_VALUE; piles];
    values.resize(piles + singles, 1);
    values.into_iter()
}

/// `reward` deniers augmentés de `extra_percent` pour cent.
///
/// Un denier ne se coupe pas : `hundredths` garde les centièmes qui restent,
/// et les ajoute à la récompense suivante.
fn with_bonus(reward: u32, extra_percent: u32, hundredths: &mut u32) -> u32 {
    let total = reward * (100 + extra_percent) + *hundredths;
    *hundredths = total % 100;
    total / 100
}

/// Laisse les deniers de chaque ennemi qui vient de tomber.
///
/// Il est retiré du jeu juste après, dans la même image : il n'est
/// dépouillé qu'une fois. Avec de la chance, il en laisse deux fois plus.
fn drop_coins(
    mut commands: Commands,
    clips: Res<CoinClips>,
    area: Res<WalkableArea>,
    obstacles: Res<Obstacles>,
    penances: Res<Penances>,
    mut hundredths: Local<u32>,
    stats: Res<MonkStats>,
    mut luck: ResMut<Luck>,
    enemies: Query<(&Health, &CoinReward, &DepthSorted, &Transform)>,
) {
    for (health, reward, body, transform) in &enemies {
        if !health.is_dead() {
            continue;
        }
        let from = transform.translation.truncate();
        let feet = from - Vec2::Y * body.body_height;
        let bounty = if luck.smiles(stats.double_coins_chance()) {
            reward.0 * 2
        } else {
            reward.0
        };
        let bounty = with_bonus(bounty, penances.extra_coins_percent(), &mut hundredths);
        let coins = split_reward(bounty);
        let angle_step = TAU / as_float(coins.len());
        for (index, value) in coins.enumerate() {
            // En rond autour de lui, la première à sa gauche.
            let direction = Vec2::from_angle(PI + angle_step * as_float(index));
            let landing = feet + direction * SCATTER_DISTANCE;
            let clip = if value == PILE_VALUE {
                &clips.pile
            } else {
                &clips.single
            };
            commands.spawn((
                Coin {
                    value,
                    motion: Motion::Falling {
                        from,
                        to: free_ground(&area, &obstacles, landing),
                        age: 0.0,
                    },
                },
                SpriteAnimation::new(clip),
                DepthSorted {
                    body_height: HALF_HEIGHT,
                },
                Transform::from_translation(from.extend(0.0)),
            ));
        }
    }
}

/// L'endroit du sol le plus proche de `point` où une pièce se voit et se
/// ramasse : ni dans un obstacle, ni contre un mur.
fn free_ground(area: &WalkableArea, obstacles: &Obstacles, point: Vec2) -> Vec2 {
    // La place des obstacles est donnée à la hauteur du centre des corps.
    let height = Vec2::Y * PLAYER_BODY_HEIGHT;
    let outside = obstacles.push_out(point + height, HALF_HEIGHT) - height;
    area.nearest_standing_point(outside, WALL_MARGIN)
}

fn as_float(count: usize) -> f32 {
    f32::from(u16::try_from(count).unwrap_or(u16::MAX))
}

/// Fait retomber les pièces, puis voler vers le moine quand il est proche, et
/// remplit la bourse quand elles l'atteignent.
fn move_coins(
    mut commands: Commands,
    time: Res<Time>,
    mut purse: ResMut<Purse>,
    mut coins: Query<(Entity, &mut Coin, &mut Transform)>,
    monks: Query<&Transform, (With<Player>, Without<Coin>)>,
) {
    let Ok(monk) = monks.single() else {
        return;
    };
    let monk = monk.translation.truncate();
    let feet = monk - Vec2::Y * PLAYER_BODY_HEIGHT;
    let delta = time.delta_secs();
    for (entity, mut coin, mut transform) in &mut coins {
        let position = transform.translation.truncate();
        match &mut coin.motion {
            Motion::Falling { from, to, age } => {
                *age += delta;
                let progress = (*age / FALL_SECONDS).min(1.0);
                let hop = (progress * PI).sin() * FALL_HEIGHT;
                let next = from.lerp(*to, progress) + Vec2::Y * hop;
                transform.translation = next.extend(transform.translation.z);
                if progress >= 1.0 {
                    coin.motion = Motion::Resting;
                }
            }
            Motion::Resting => {
                if position.distance(feet) <= ATTRACTION_DISTANCE {
                    coin.motion = Motion::Attracted { age: 0.0 };
                }
            }
            Motion::Attracted { age } => {
                *age += delta;
                let next = position.move_towards(monk, ATTRACTION * *age * delta);
                transform.translation = next.extend(transform.translation.z);
                if next.distance(monk) <= PICK_UP_DISTANCE {
                    purse.gain(coin.value);
                    commands.entity(entity).despawn();
                }
            }
        }
    }
}

/// Le moine rentre vainqueur : il emporte les pièces restées au sol. Elles
/// disparaissent avec l'étage.
fn gather_remaining_coins(mut purse: ResMut<Purse>, coins: Query<&Coin>) {
    for coin in &coins {
        purse.gain(coin.value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::obstacles::Obstacle;

    #[test]
    fn a_reward_is_split_without_losing_a_coin() {
        for reward in 0..50 {
            assert_eq!(split_reward(reward).sum::<u32>(), reward);
        }
    }

    #[test]
    fn small_bonuses_add_up_to_whole_coins() {
        let mut hundredths = 0;
        let total: u32 = (0..10).map(|_| with_bonus(1, 30, &mut hundredths)).sum();
        assert_eq!(total, 13);
        assert_eq!(with_bonus(20, 0, &mut hundredths), 20);
    }

    #[test]
    fn big_rewards_fall_in_piles() {
        let coins: Vec<u32> = split_reward(21).collect();
        assert_eq!(coins, vec![PILE_VALUE, PILE_VALUE, 1]);
    }

    #[test]
    fn a_coin_never_lies_in_an_obstacle() {
        let floor = Rect::from_center_size(Vec2::ZERO, Vec2::splat(800.0));
        let area = WalkableArea::hall(floor);
        // La place d'un banc, le plus large des obstacles.
        let solid = Rect::from_center_size(Vec2::ZERO, Vec2::new(128.0, 28.0));
        let obstacles = Obstacles(vec![Obstacle {
            solid,
            is_tall: false,
        }]);
        let on_the_ground = Vec2::Y * PLAYER_BODY_HEIGHT;
        for x in -70..=70_i8 {
            for y in -20..=20_i8 {
                let wanted = Vec2::new(x.into(), y.into()) - on_the_ground;
                let landing = free_ground(&area, &obstacles, wanted);
                assert!(!solid.contains(landing + on_the_ground), "{landing}");
            }
        }
    }
}
