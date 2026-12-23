//! Sprites : planches d'images, animations, effets et ordre d'affichage.
//!
//! - `manifest` lit la description des planches (fichiers JSON) ;
//! - `loader` charge les planches ;
//! - `clip` : une animation prête à jouer ;
//! - `animation` joue les animations sur les entités ;
//! - `effect` : les animations jouées une fois puis retirées (impacts…) ;
//! - `depth` : qui est dessiné devant qui ;
//! - `gauge` : les jauges de l'interface, une image par niveau.
//!
//! Vue 3/4 : la position d'un personnage (celle de sa hitbox) est le centre
//! de son corps, quelques dizaines de pixels au-dessus de ses pieds. Cette
//! hauteur sert à poser l'image ([`Pivot::AboveGround`]), l'ombre
//! ([`body_shadow`]) et à trier les personnages ([`DepthSorted`]).

use bevy::prelude::*;
use bevy::transform::TransformSystems;

mod animation;
mod clip;
mod depth;
mod effect;
mod gauge;
mod loader;
mod manifest;

pub use animation::{PlaysWhilePaused, SpriteAnimation};
pub use clip::Clip;
pub use depth::{
    DepthSorted, EFFECT_Z, FRONT_WALL_Z, GROUND_EFFECT_Z, PROJECTILE_Z, body_shadow,
    depth_of_ground,
};
pub use effect::{OneShotEffect, one_shot_effect};
pub use loader::{ClipLoader, ClipSet, Pivot};
pub use manifest::SheetSource;
pub(crate) use manifest::sheet_source;

/// Les effets communs à plusieurs modules : projectiles, impacts, sceaux…
pub const EFFECTS: SheetSource = sheet_source!("effets", "fx.json");
/// L'ombre ronde sous les personnages.
pub const SHADOW_IMAGE: &str = "effets/ombre.png";
/// Les planches de l'interface (jauges).
pub const UI_SHEETS: SheetSource = sheet_source!("ath", "ath.json");
/// Les icônes et les effets des prières.
pub const PRAYER_SHEETS: SheetSource = sheet_source!("prieres", "prieres.json");
/// Les images de l'interface sont affichées à deux fois leur taille.
pub const UI_SCALE: f32 = 2.0;

/// Joue les animations et range les personnages du fond vers l'avant.
pub struct SpritesPlugin;

impl Plugin for SpritesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (
                (
                    animation::advance_animations,
                    animation::show_current_frames,
                )
                    .chain(),
                effect::remove_finished_effects.after(animation::advance_animations),
                depth::sort_by_depth.before(TransformSystems::Propagate),
            ),
        );
    }
}

/// Prépare une app de test à charger des planches (sans rien afficher). À
/// appeler avant d'ajouter les plugins du jeu.
#[cfg(test)]
pub(crate) fn init_sprite_assets(app: &mut App) {
    app.init_asset::<Image>().init_asset::<TextureAtlasLayout>();
}
