//! The game, split into four parts:
//!
//! * `canvas`: the entry point used by `main`; it renders everything and forwards events.
//! * `controller`: movement of the player, and the glue which updates the opponent, without any rendering.
//! * `opponent`: an opponent and how it attacks (position, timing, trajectory and images of its projectiles).
//! * `projectile`: the physics of a thrown projectile (parabola and spin), without any rendering.
//! * `background`: the parallax scrolling background layers.
//! * `sprite` and `assets`: sprites for the characters and loading of images and fonts.

pub use self::canvas::Canvas;

mod assets;
mod background;
mod canvas;
mod controller;
mod opponent;
mod projectile;
mod sprite;
