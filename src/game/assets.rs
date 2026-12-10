//! Helpers to load images and fonts from the `assets` folder.

use opengl_graphics::{Texture, TextureSettings};
use std::path::PathBuf;
use std::sync::OnceLock;

/// The `assets` folder, searched only once.
fn assets_folder() -> &'static PathBuf {
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    FOLDER.get_or_init(|| {
        find_folder::Search::ParentsThenKids(3, 3)
            .for_folder("assets")
            .expect("folder 'assets' not found; run the game from the project directory")
    })
}

/// The full path of a file inside of the assets folder.
pub fn path(file: &str) -> PathBuf {
    assets_folder().join(file)
}

/// Loads a background layer from `assets/layers`.
pub fn texture(name: &str) -> Texture {
    load("layers/", name)
}

/// Loads a character image from `assets/icons`.
pub fn icon(name: &str) -> Texture {
    load("icons/", name)
}

fn load(folder: &str, name: &str) -> Texture {
    let path = path(&format!("{}{}", folder, name));
    Texture::from_path(&path, &TextureSettings::new())
        .unwrap_or_else(|e| panic!("can not load image {:?}: {}", path, e))
}
