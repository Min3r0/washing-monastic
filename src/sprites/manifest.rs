//! Description des planches : un fichier JSON par dossier de sprites, écrit
//! par les scripts qui dessinent les images (d'où les clés en français).
//!
//! Le JSON est inclus dans le programme à la compilation : s'il manque, le
//! jeu ne compile pas, au lieu de planter chez le joueur.

use std::collections::HashMap;

use serde::Deserialize;

/// Un dossier de planches et sa description.
#[derive(Debug, Clone, Copy)]
pub struct SheetSource {
    /// Dossier des images, depuis `assets/`.
    pub folder: &'static str,
    /// Contenu du fichier JSON du dossier.
    pub manifest: &'static str,
}

/// `sheet_source!("effets", "fx.json")` : le dossier `assets/sprites/effets`
/// décrit par son fichier `fx.json`.
macro_rules! sheet_source {
    ($folder:literal, $file:literal) => {
        $crate::sprites::SheetSource {
            folder: concat!("sprites/", $folder),
            manifest: include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/sprites/",
                $folder,
                "/",
                $file
            )),
        }
    };
}
pub(crate) use sheet_source;

/// Toutes les animations d'un dossier.
#[derive(Debug, Deserialize)]
pub(super) struct Manifest {
    /// Le pixel posé sur le sol, pour les personnages.
    #[serde(rename = "point_au_sol")]
    pub(super) ground_point: [f32; 2],
    #[serde(rename = "animations")]
    pub(super) clips: HashMap<String, ClipManifest>,
}

/// Une planche : ses images sont côte à côte, toutes de la même taille.
#[derive(Debug, Deserialize)]
pub(super) struct ClipManifest {
    #[serde(rename = "fichier")]
    pub(super) file: String,
    #[serde(rename = "images")]
    pub(super) frame_count: u32,
    #[serde(rename = "largeur")]
    pub(super) frame_width: u16,
    #[serde(rename = "hauteur")]
    pub(super) frame_height: u16,
    #[serde(rename = "durees_ms")]
    pub(super) frame_durations_ms: Vec<u16>,
    #[serde(rename = "boucle")]
    pub(super) looping: bool,
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    const SOURCES: [SheetSource; 30] = [
        sheet_source!("personnages/moine/hosties", "moine-hosties.json"),
        sheet_source!("personnages/moine/encensoir", "moine-encensoir.json"),
        sheet_source!("personnages/moine/patene", "moine-patene.json"),
        sheet_source!("personnages/moine/ostensoir", "moine-ostensoir.json"),
        sheet_source!("personnages/moine/goupillon", "moine-goupillon.json"),
        sheet_source!("personnages/moine/crosse", "moine-crosse.json"),
        sheet_source!("personnages/moine/ferule", "moine-ferule.json"),
        sheet_source!("personnages/moine/chapelet", "moine-chapelet.json"),
        sheet_source!("personnages/moine/cierges", "moine-cierges.json"),
        sheet_source!("personnages/moine/missel", "moine-missel.json"),
        sheet_source!("personnages/fonceur", "fonceur.json"),
        sheet_source!("personnages/tireur", "tireur.json"),
        sheet_source!("personnages/prieur", "prieur.json"),
        sheet_source!("personnages/colosse", "colosse.json"),
        sheet_source!("personnages/abbesse", "abbesse.json"),
        sheet_source!("effets-boss", "fx-boss.json"),
        sheet_source!("personnages/diablotin", "diablotin.json"),
        sheet_source!("personnages/croise", "croise.json"),
        sheet_source!("personnages/gargouille", "gargouille.json"),
        sheet_source!("personnages/fossoyeur", "fossoyeur.json"),
        sheet_source!("personnages/feu-follet", "feu-follet.json"),
        sheet_source!("personnages/dame-blanche", "dame-blanche.json"),
        sheet_source!("effets-ennemis", "fx-ennemis.json"),
        sheet_source!("effets", "fx.json"),
        sheet_source!("effets-armes", "fx-armes.json"),
        sheet_source!("prieres", "prieres.json"),
        sheet_source!("salles", "salles.json"),
        sheet_source!("ath", "ath.json"),
        sheet_source!("objets", "objets.json"),
        sheet_source!("monastere", "cierges.json"),
    ];

    /// Largeur maximale d'une image acceptée par toutes les cartes graphiques.
    const MAX_TEXTURE_WIDTH: u32 = 8192;

    #[test]
    fn every_sheet_is_consistent_and_its_image_exists() {
        for source in SOURCES {
            let manifest: Manifest =
                serde_json::from_str(source.manifest).expect("le JSON doit être lisible");
            assert!(!manifest.clips.is_empty(), "{}", source.folder);
            for (name, clip) in manifest.clips {
                let durations = clip.frame_durations_ms.len();
                assert_eq!(usize::try_from(clip.frame_count), Ok(durations), "{name}");
                assert!(clip.frame_count * u32::from(clip.frame_width) <= MAX_TEXTURE_WIDTH);
                let image = Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("assets")
                    .join(source.folder)
                    .join(&clip.file);
                assert!(image.is_file(), "{} manque", image.display());
            }
        }
    }
}
