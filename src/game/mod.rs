//! The game, split into four parts:
//!
//! * `canvas`: the entry point used by `main`; it renders everything and forwards events.
//! * `controller`: movement and game state of the player and the opponent, without any rendering.
//! * `projectile`: the physics of a thrown projectile (parabola and spin), without any rendering.
//! * `background`: the parallax scrolling background layers.
//! * `figures` and `assets`: sprites for the characters and loading of images and fonts.

pub use self::canvas::Canvas;

mod assets;
mod background;
mod canvas;
mod controller;
mod figures;
mod projectile;
