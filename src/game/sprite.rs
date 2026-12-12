use graphics::{ImageSize, Transformed};
use opengl_graphics::{GlGraphics, Texture};
use sprite::Sprite as PistonSprite;
use std::rc::Rc;

use crate::game::assets;

/// An image of the game, e.g. the witch, the opponent or a projectile.
pub struct Sprite {
    //None for a sprite without an image, see `Sprite::headless`
    sprite: Option<PistonSprite<Texture>>,
    dimension: [u32; 2],
}

impl std::fmt::Debug for Sprite {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("Sprite").field("dimension", &self.dimension).finish()
    }
}

impl Sprite {
    /// Creates a sprite from an image of the `icons` folder.
    pub fn new(image_name: &str) -> Sprite {
        let texture = assets::icon(image_name);
        let dimension = [texture.get_width(), texture.get_height()];
        let sprite = PistonSprite::from_texture(Rc::new(texture));
        Sprite {
            sprite: Some(sprite),
            dimension,
        }
    }

    /// A sprite which has the given size but no image and draws nothing.
    /// It needs no OpenGL context, so it can be used in unit tests.
    #[cfg(test)]
    pub fn headless(dimension: [u32; 2]) -> Sprite {
        Sprite {
            sprite: None,
            dimension,
        }
    }

    /// Width and height of the image.
    pub fn get_dimension(&self) -> [u32; 2] {
        self.dimension
    }

    /// Draws the sprite at `loc`, relative to the transformation `mat`.
    pub fn draw_at(&self, loc: [f64; 2], mat: [[f64; 3]; 2], g: &mut GlGraphics) {
        if let Some(sprite) = &self.sprite {
            sprite.draw(mat.trans(loc[0], loc[1]), g);
        }
    }

    /// Like `draw_at`, but rotated by `degrees` around the center of the image.
    pub fn draw_rotated_at(&self, loc: [f64; 2], degrees: f64, mat: [[f64; 3]; 2], g: &mut GlGraphics) {
        if let Some(sprite) = &self.sprite {
            sprite.draw(mat.trans(loc[0], loc[1]).rot_deg(degrees), g);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headless_sprite_reports_its_dimension() {
        assert_eq!(Sprite::headless([4, 3]).get_dimension(), [4, 3]);
    }
}
