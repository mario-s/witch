use graphics::{ImageSize, Transformed};
use opengl_graphics::{GlGraphics, Texture};
use sprite::Sprite as PistonSprite;
use std::rc::Rc;

use crate::game::assets;

pub const WITCH: &str = "witch-icon.png";

/// An image of the game, e.g. the witch, the opponent or a projectile.
pub struct Sprite {
    sprite: PistonSprite<Texture>,
    dimension: [u32; 2],
}

impl Sprite {
    /// Creates a sprite from an image of the `icons` folder.
    pub fn new(image_name: &str) -> Sprite {
        let texture = assets::icon(image_name);
        let dimension = [texture.get_width(), texture.get_height()];
        let sprite = PistonSprite::from_texture(Rc::new(texture));
        Sprite { sprite, dimension }
    }

    /// Width and height of the image.
    pub fn get_dimension(&self) -> [u32; 2] {
        self.dimension
    }

    /// Draws the sprite at `loc`, relative to the transformation `mat`.
    pub fn draw_at(&self, loc: [f64; 2], mat: [[f64; 3]; 2], g: &mut GlGraphics) {
        self.sprite.draw(mat.trans(loc[0], loc[1]), g);
    }

    /// Like `draw_at`, but rotated by `degrees` around the center of the image.
    pub fn draw_rotated_at(&self, loc: [f64; 2], degrees: f64, mat: [[f64; 3]; 2], g: &mut GlGraphics) {
        self.sprite.draw(mat.trans(loc[0], loc[1]).rot_deg(degrees), g);
    }
}
