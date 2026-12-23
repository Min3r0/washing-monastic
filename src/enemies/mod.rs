//! Ennemis : huit types de monstres et le boss de l'étage.
//!
//! Chaque type a son module (apparence, comportement). `body` et `steering`
//! rassemblent ce que plusieurs partagent. Tous partagent le
//! marqueur [`Enemy`], le camp [`Team::Enemies`](crate::combat::Team) et des
//! points de vie : les hosties du moine les blessent et les tuent.
//!
//! Ce module ne décide pas où ni quand les ennemis apparaissent : ce sont
//! les salles du donjon qui les appellent avec [`EnemyAssets::spawn`].

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::combat::Health;
use crate::obstacles::Obstacles;
use crate::penances::Penances;
use crate::player::Player;
use crate::run::RunScoped;
use crate::sprites::{
    Clip, ClipLoader, DepthSorted, EFFECTS, GROUND_EFFECT_Z, Pivot, SpriteAnimation, body_shadow,
    one_shot_effect,
};

mod body;
mod boss;
mod charger;
mod crusader;
mod gargoyle;
mod gravedigger;
mod imp;
mod shooter;
mod steering;
mod white_lady;
mod will_o_wisp;

pub use boss::{Boss, BossHealthBar, BossHealthBarFill};
use boss::{BossAssets, spawn_boss};
#[cfg(test)]
pub(crate) use charger::Charger;
use charger::{ChargerAssets, spawn_charger};
use crusader::{CrusaderAssets, spawn_crusader};
use gargoyle::{GargoyleAssets, spawn_gargoyle};
use gravedigger::{GravediggerAssets, spawn_gravedigger};
use imp::{ImpAssets, spawn_imp};
use shooter::{ShooterAssets, spawn_shooter};
use white_lady::{WhiteLadyAssets, spawn_white_lady};
use will_o_wisp::{WillOWispAssets, spawn_will_o_wisp};

/// Fait apparaître les ennemis et les fait agir.
pub struct EnemiesPlugin;

impl Plugin for EnemiesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ArrivalSeal>()
            .init_resource::<Obstacles>()
            .init_resource::<Penances>()
            .add_plugins((
                boss::BossPlugin,
                charger::ChargerPlugin,
                shooter::ShooterPlugin,
                imp::ImpPlugin,
                crusader::CrusaderPlugin,
                gargoyle::GargoylePlugin,
                gravedigger::GravediggerPlugin,
                will_o_wisp::WillOWispPlugin,
                white_lady::WhiteLadyPlugin,
            ))
            .add_systems(
                Update,
                (
                    finish_emerging,
                    toughen_new_enemies,
                    body::cancel_rings_of_stunned,
                ),
            );
    }
}

/// Marqueur commun à tous les ennemis.
#[derive(Component, Debug)]
#[require(RunScoped)]
pub struct Enemy;

/// Un ennemi qui sort de terre : il ne bouge pas et n'attaque pas encore.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
struct Emerging {
    /// Temps restant avant qu'il se mette en marche, en secondes.
    remaining: f32,
}

/// Le sceau qui brille au sol là où un ennemi va apparaître.
#[derive(Resource)]
struct ArrivalSeal(Clip);

impl FromWorld for ArrivalSeal {
    fn from_world(world: &mut World) -> Self {
        let effects = ClipLoader::new(world).load(EFFECTS, Pivot::Center);
        Self(effects.clip("sceau-arrivee"))
    }
}

/// Les types d'ennemis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    /// Court droit sur le moine.
    Charger,
    /// Garde ses distances et lance des malédictions.
    Shooter,
    /// Petit et rapide, il griffe puis s'enfuit. Il vient en bande.
    Imp,
    /// Lent, son bouclier arrête les premiers coups.
    Crusader,
    /// Immobile, elle bondit sur le moine.
    Gargoyle,
    /// Garde ses distances et déterre des fonceurs.
    Gravedigger,
    /// Flotte jusqu'au moine et explose.
    WillOWisp,
    /// Disparaît et revient crier derrière le moine.
    WhiteLady,
    /// Le boss de l'étage, seul dans sa grande salle.
    Boss,
}

impl EnemyKind {
    /// Hauteur du centre du corps au-dessus des pieds, en pixels.
    fn body_height(self) -> f32 {
        match self {
            Self::Charger => charger::BODY_HEIGHT,
            Self::Shooter => shooter::BODY_HEIGHT,
            Self::Imp => imp::BODY_HEIGHT,
            Self::Crusader => crusader::BODY_HEIGHT,
            Self::Gargoyle => gargoyle::BODY_HEIGHT,
            Self::Gravedigger => gravedigger::BODY_HEIGHT,
            Self::WillOWisp => will_o_wisp::BODY_HEIGHT,
            Self::WhiteLady => white_lady::BODY_HEIGHT,
            Self::Boss => boss::BODY_HEIGHT,
        }
    }
}

/// Apparence de tous les ennemis, pour les faire apparaître depuis un
/// système d'un autre module.
#[derive(SystemParam)]
pub struct EnemyAssets<'w> {
    charger: Res<'w, ChargerAssets>,
    shooter: Res<'w, ShooterAssets>,
    imp: Res<'w, ImpAssets>,
    crusader: Res<'w, CrusaderAssets>,
    gargoyle: Res<'w, GargoyleAssets>,
    gravedigger: Res<'w, GravediggerAssets>,
    will_o_wisp: Res<'w, WillOWispAssets>,
    white_lady: Res<'w, WhiteLadyAssets>,
    boss: Res<'w, BossAssets>,
    seal: Res<'w, ArrivalSeal>,
}

impl EnemyAssets<'_> {
    /// Fait briller un sceau au sol, pendant `seconds` secondes, là où un
    /// ennemi de type `kind` va apparaître : le joueur sait où ne pas rester.
    pub fn announce(&self, commands: &mut Commands, kind: EnemyKind, position: Vec2, seconds: f32) {
        let ground = position - Vec2::new(0.0, kind.body_height());
        commands.spawn(one_shot_effect(
            SpriteAnimation::new(&self.seal.0).lasting(seconds),
            ground.extend(GROUND_EFFECT_Z),
        ));
    }

    /// Fait apparaître un ennemi de type `kind` à `position`.
    pub fn spawn(&self, commands: &mut Commands, kind: EnemyKind, position: Vec2) {
        match kind {
            EnemyKind::Charger => {
                spawn_charger(commands, &self.charger, position);
            }
            EnemyKind::Shooter => spawn_shooter(commands, &self.shooter, position),
            EnemyKind::Imp => spawn_imp(commands, &self.imp, position),
            EnemyKind::Crusader => spawn_crusader(commands, &self.crusader, position),
            EnemyKind::Gargoyle => spawn_gargoyle(commands, &self.gargoyle, position),
            EnemyKind::Gravedigger => spawn_gravedigger(commands, &self.gravedigger, position),
            EnemyKind::WillOWisp => spawn_will_o_wisp(commands, &self.will_o_wisp, position),
            EnemyKind::WhiteLady => spawn_white_lady(commands, &self.white_lady, position),
            EnemyKind::Boss => spawn_boss(commands, &self.boss, position),
        }
    }
}

/// Ce que tous les ennemis ont en commun à l'écran : ils sortent de terre,
/// ont une ombre et sont rangés en profondeur.
fn emerging_body(
    arrival: &Clip,
    shadow: &Handle<Image>,
    position: Vec2,
    body_height: f32,
    shadow_scale: f32,
) -> impl Bundle {
    (
        Emerging {
            remaining: arrival.duration(),
        },
        SpriteAnimation::new(arrival),
        DepthSorted { body_height },
        Transform::from_translation(position.extend(0.0)),
        children![body_shadow(shadow.clone(), body_height, shadow_scale)],
    )
}

/// Laisse agir les ennemis qui ont fini de sortir de terre.
fn finish_emerging(
    mut commands: Commands,
    time: Res<Time>,
    mut enemies: Query<(Entity, &mut Emerging)>,
) {
    for (entity, mut emerging) in &mut enemies {
        emerging.remaining -= time.delta_secs();
        if emerging.remaining <= 0.0 {
            commands.entity(entity).remove::<Emerging>();
        }
    }
}

/// Donne aux ennemis qui arrivent la vie en plus due aux pénitences, y
/// compris à ceux que le boss appelle.
fn toughen_new_enemies(
    penances: Res<Penances>,
    mut newcomers: Query<&mut Health, (With<Enemy>, Added<Health>)>,
) {
    for mut health in &mut newcomers {
        health.toughen(penances.enemy_health_factor());
    }
}

/// Les ennemis sont dessinés tournés vers la gauche : faut-il retourner
/// l'image pour regarder dans la direction `towards` ?
fn faces_right(towards: Vec2) -> bool {
    towards.x > 0.0
}

/// Position du moine, s'il est en jeu.
fn player_position(players: &Query<&Transform, (With<Player>, Without<Enemy>)>) -> Option<Vec2> {
    players
        .single()
        .ok()
        .map(|transform| transform.translation.truncate())
}

#[cfg(test)]
mod tests;
