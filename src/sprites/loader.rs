//! Chargement des planches : du dossier de sprites aux animations prêtes à jouer.

use std::collections::HashMap;

use bevy::prelude::*;

use super::Clip;
use super::manifest::{ClipManifest, Manifest, SheetSource};

/// Quel pixel des planches se pose sur la position de l'entité.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pivot {
    /// Le centre de l'image (effets, projectiles).
    Center,
    /// Le centre du corps d'un personnage : à cette hauteur, en pixels,
    /// au-dessus du point où il touche le sol.
    AboveGround(f32),
}

/// Les animations d'un dossier, rangées par nom.
#[derive(Debug, Default)]
pub struct ClipSet {
    folder: &'static str,
    clips: HashMap<String, Clip>,
}

impl ClipSet {
    /// L'animation `name`. Si elle n'existe pas, le jeu continue avec une
    /// animation vide et signale l'erreur.
    #[must_use]
    pub fn clip(&self, name: &str) -> Clip {
        let clip = self.clips.get(name);
        debug_assert!(
            clip.is_some(),
            "animation {name} absente de {}",
            self.folder
        );
        clip.cloned().unwrap_or_else(|| {
            error!("Animation « {name} » introuvable dans {}", self.folder);
            Clip::default()
        })
    }
}

/// Charge les planches au démarrage du jeu.
///
/// Fait pour les ressources créées avec `FromWorld` : elles sont prêtes dès
/// l'ajout du plugin, avant que la première entité n'apparaisse.
pub struct ClipLoader<'w> {
    world: &'w mut World,
}

impl<'w> ClipLoader<'w> {
    /// Un chargeur qui travaille dans `world`. Les plugins de Bevy qui gèrent
    /// les fichiers et les images doivent déjà être en place.
    pub fn new(world: &'w mut World) -> Self {
        Self { world }
    }

    /// Une image seule, de `assets/sprites/`.
    #[must_use]
    pub fn image(&self, path: &str) -> Handle<Image> {
        self.world
            .resource::<AssetServer>()
            .load(format!("sprites/{path}"))
    }

    /// Toutes les animations de `source`.
    #[must_use]
    pub fn load(&mut self, source: SheetSource, pivot: Pivot) -> ClipSet {
        let folder = source.folder;
        let manifest: Manifest = match serde_json::from_str(source.manifest) {
            Ok(manifest) => manifest,
            Err(error) => {
                error!("Description illisible pour {folder} : {error}");
                return ClipSet::default();
            }
        };
        let ground = Vec2::from(manifest.ground_point);
        let clips = manifest
            .clips
            .into_iter()
            .map(|(name, clip)| {
                let center = Vec2::new(
                    f32::from(clip.frame_width) / 2.0,
                    f32::from(clip.frame_height) / 2.0,
                );
                let pivot = match pivot {
                    Pivot::Center => center,
                    // Dans une image, y va vers le bas : on monte en soustrayant.
                    Pivot::AboveGround(height) => ground - Vec2::new(0.0, height),
                };
                (name, self.load_clip(folder, &clip, pivot))
            })
            .collect();
        ClipSet { folder, clips }
    }

    fn load_clip(&mut self, folder: &str, manifest: &ClipManifest, pivot: Vec2) -> Clip {
        let image = self
            .world
            .resource::<AssetServer>()
            .load(format!("{folder}/{}", manifest.file));
        let frame_size = UVec2::new(manifest.frame_width.into(), manifest.frame_height.into());
        let layout = self.world.resource_mut::<Assets<TextureAtlasLayout>>().add(
            TextureAtlasLayout::from_grid(frame_size, manifest.frame_count, 1, None, None),
        );
        Clip::from_sheet(manifest, image, layout).with_pivot(pivot)
    }
}
