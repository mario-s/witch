use graphics::{ImageSize, Transformed};
use opengl_graphics::{GlGraphics, Texture};
use sprite::*;
use std::rc::Rc;

use crate::game::assets;

pub const WITCH: &str = "witch-icon.png";
pub const APE: &str = "ape-44564.png";
pub const PROJECTILE: &str = "banana.png";

/// A character of the game, e.g. the witch or the ape.
pub struct Figure {
    sprite: Sprite<Texture>,
    dimension: [u32; 2],
}

impl Figure {
    /// Creates a figure from an image of the `icons` folder.
    pub fn new(image_name: &str) -> Figure {
        let texture = assets::icon(image_name);
        let dimension = [texture.get_width(), texture.get_height()];
        let sprite = Sprite::from_texture(Rc::new(texture));
        Figure { sprite, dimension }
    }

    /// Width and height of the image.
    pub fn get_dimension(&self) -> [u32; 2] {
        self.dimension
    }

    /// Draws the figure at `loc`, relative to the transformation `mat`.
    pub fn draw_at(&self, loc: [f64; 2], mat: [[f64; 3]; 2], g: &mut GlGraphics) {
        self.sprite.draw(mat.trans(loc[0], loc[1]), g);
    }

    /// Like `draw_at`, but rotated by `degrees` around the center of the image.
    pub fn draw_rotated_at(&self, loc: [f64; 2], degrees: f64, mat: [[f64; 3]; 2], g: &mut GlGraphics) {
        self.sprite.draw(mat.trans(loc[0], loc[1]).rot_deg(degrees), g);
    }
}
