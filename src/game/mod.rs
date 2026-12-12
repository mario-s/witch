//! The game, split into four parts:
//!
//! * `canvas`: the entry point used by `main`; it renders everything and forwards events.
//! * `controller`: brings the player and the opponent together (key handling, updates, drawing).
//! * `opponent`: an opponent, how it attacks and how it is drawn (position, timing, trajectory and images of its projectiles).
//! * `player`: the player, how it moves and how it is drawn (a spec and a state, like the opponent).
//! * `projectile`: the physics of a thrown projectile (parabola and spin), without any rendering.
//! * `background`: the parallax scrolling background layers.
//! * `sprite` and `assets`: the images of the player and opponent and loading of images and fonts.

pub use self::canvas::Canvas;

mod assets;
mod background;
mod canvas;
mod controller;
mod opponent;
mod player;
mod projectile;
mod sprite;
