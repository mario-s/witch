//! The player: where it is, and how it moves.
//!
//! Like an opponent, the player is described by a spec: its image and how it moves.
//! Everything which makes up a kind of player belongs there, see `PlayerSpec::witch`.

use opengl_graphics::GlGraphics;

use crate::game::sprite::Sprite;

/// The data which describes one kind of player.
#[derive(Debug, Clone, Copy)]
pub struct PlayerSpec {
    /// File name of the player's image in `assets/icons`.
    pub image: &'static str,
    /// Speed in pixels per update at full momentum.
    pub speed: f64,
    /// The momentum ranges from 0.0 (standing still) to this value (full speed).
    pub max_momentum: f64,
    /// How fast the momentum decreases per second after a key was released.
    pub deceleration: f64,
    /// Below this value the momentum is set to 0.0.
    pub min_momentum: f64,
}

impl PlayerSpec {
    /// The witch, which is the only player so far.
    pub fn witch() -> PlayerSpec {
        PlayerSpec {
            image: "witch-icon.png",
            speed: 10.0,
            max_momentum: 1.0,
            deceleration: 2.0,
            min_momentum: 0.01,
        }
    }
}

/// The direction in which the player moves.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Direction {
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
    NW,
    None,
}

impl Direction {
    /// The horizontal and vertical step of this direction: -1.0 is left/up, 1.0 is right/down.
    fn vector(&self) -> (f64, f64) {
        match self {
            Direction::N => (0.0, -1.0),
            Direction::NE => (1.0, -1.0),
            Direction::E => (1.0, 0.0),
            Direction::SE => (1.0, 1.0),
            Direction::S => (0.0, 1.0),
            Direction::SW => (-1.0, 1.0),
            Direction::W => (-1.0, 0.0),
            Direction::NW => (-1.0, -1.0),
            Direction::None => (0.0, 0.0),
        }
    }
}

/// The state of a player: where it is, and in which direction and how fast it moves.
#[derive(Debug)]
pub struct Player {
    spec: PlayerSpec,
    sprite: Sprite,
    /// The center of the player.
    pub location: [f64; 2],
    //the player may move within these bounds, [x, y] each
    min: [f64; 2],
    max: [f64; 2],
    //true while the player is speeding up, e.g. while a key is held down
    accelerating: bool,
    direction: Direction,
    //current speed factor of the player, see `PlayerSpec::max_momentum`
    momentum: f64,
    at_horizontal_edge: bool,
    at_vertical_edge: bool,
}

impl Player {
    /// Creates the player in front of a background of the given size. It loads its own image.
    pub fn new(background_dimension: [f64; 2]) -> Player {
        //to use a different player this spec has to be exchanged
        let spec = PlayerSpec::witch();
        Player::with_sprite(spec, Sprite::new(spec.image), background_dimension)
    }

    /// Like `new`, but with an image-less sprite of the given size, for unit tests.
    #[cfg(test)]
    pub fn headless(spec: PlayerSpec, dimension: [u32; 2], background_dimension: [f64; 2]) -> Player {
        Player::with_sprite(spec, Sprite::headless(dimension), background_dimension)
    }

    fn with_sprite(spec: PlayerSpec, sprite: Sprite, background_dimension: [f64; 2]) -> Player {
        //the player location is its center, so the bounds are inset by half of the player's size
        let dimension = sprite.get_dimension();
        let half = [dimension[0] as f64 / 2.0, dimension[1] as f64 / 2.0];
        Player {
            spec,
            sprite,
            location: [(background_dimension[0] / 2.0) - 50.0, background_dimension[1] / 2.0],
            min: half,
            max: [background_dimension[0] - half[0], background_dimension[1] - half[1]],
            accelerating: false,
            direction: Direction::None,
            momentum: 0.0,
            at_horizontal_edge: false,
            at_vertical_edge: false,
        }
    }

    /// Draws the player at its location, relative to the transformation `mat`.
    pub fn draw(&self, mat: [[f64; 3]; 2], g: &mut GlGraphics) {
        self.sprite.draw_at(self.location, mat, g);
    }

    /// Sets the direction in which the player moves.
    pub fn set_direction(&mut self, direction: Direction) {
        self.direction = direction;
    }

    /// While accelerating the momentum grows, otherwise the player slows down.
    pub fn set_accelerating(&mut self, accelerating: bool) {
        self.accelerating = accelerating;
    }

    /// Advances the player by `dt` seconds.
    pub fn update(&mut self, dt: f64) {
        if self.accelerating {
            if self.momentum < self.spec.max_momentum {
                self.momentum += dt;
            }
        } else if self.momentum > 0.0 {
            self.slow_down(dt);
        }
        self.update_position();
    }

    //decelerate the player
    fn slow_down(&mut self, dt: f64) {
        //decelerate when player is not at the edge
        if !self.at_vertical_edge && !self.at_horizontal_edge {
            let v = self.momentum - (dt * self.spec.deceleration);
            //when it is smaller than a minimum we will set it to 0.0
            if v < self.spec.min_momentum {
                self.momentum = 0.0;
            } else {
                self.momentum = v;
            }
        } else {
            //full stop
            self.momentum = 0.0;
        }
    }

    fn update_position(&mut self) {
        let (dx, dy) = self.direction.vector();
        if dx != 0.0 {
            self.move_horizontal(dx * self.spec.speed);
        }
        if dy != 0.0 {
            self.move_vertical(dy * self.spec.speed);
        }
    }

    fn move_horizontal(&mut self, velo: f64) {
        self.at_horizontal_edge = !self.move_along(0, velo);
    }

    fn move_vertical(&mut self, velo: f64) {
        self.at_vertical_edge = !self.move_along(1, velo);
    }

    /// Moves the player along one axis (0 = x, 1 = y), scaled by the current momentum.
    /// Returns false and does not move if the player would leave the frame.
    fn move_along(&mut self, axis: usize, velo: f64) -> bool {
        let next = self.location[axis] + (self.momentum * velo);
        if (self.min[axis]..=self.max[axis]).contains(&next) {
            self.location[axis] = next;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    //a player in the middle of a 20x20 background
    fn setup() -> Player {
        let mut p = Player::headless(PlayerSpec::witch(), [2, 2], [20.0, 20.0]);
        p.location = [10.0, 10.0];
        p
    }

    #[test]
    fn witch_uses_the_witch_image() {
        assert_eq!(PlayerSpec::witch().image, "witch-icon.png");
    }

    #[test]
    fn player_moves_right_while_accelerating() {
        let mut p = setup();
        p.set_direction(Direction::E);
        p.set_accelerating(true);
        p.update(0.1);
        assert!(p.location[0] > 10.0);
        assert_eq!(p.location[1], 10.0);
    }

    #[test]
    fn player_moves_diagonally() {
        let mut p = setup();
        p.set_direction(Direction::NE);
        p.set_accelerating(true);
        p.update(0.1);
        assert!(p.location[0] > 10.0);
        assert!(p.location[1] < 10.0);
    }

    #[test]
    fn player_stays_within_the_frame() {
        let mut p = setup();
        p.set_direction(Direction::E);
        p.set_accelerating(true);
        for _ in 0..100 {
            p.update(0.1);
        }
        assert!(p.location[0] <= p.max[0]);
        assert!(p.at_horizontal_edge);
    }

    #[test]
    fn player_slows_down_gradually_after_release() {
        let mut p = setup();
        p.set_direction(Direction::E);
        p.set_accelerating(true);
        p.update(0.5);
        let momentum = p.momentum;
        let x = p.location[0];
        p.set_accelerating(false);
        p.update(0.1);
        //in open space the player is slower, but neither stopped nor standing still
        assert!(p.momentum > 0.0);
        assert!(p.momentum < momentum);
        assert!(p.location[0] > x);
    }

    #[test]
    fn momentum_reaches_zero_after_release() {
        let mut p = setup();
        p.set_direction(Direction::E);
        p.set_accelerating(true);
        p.update(0.5);
        assert!(p.momentum > 0.0);
        p.set_accelerating(false);
        for _ in 0..100 {
            p.update(0.1);
        }
        assert_eq!(p.momentum, 0.0);
        //the player does not move any more
        let x = p.location[0];
        p.update(0.1);
        assert_eq!(p.location[0], x);
    }

    #[test]
    fn hitting_the_edge_stops_momentum() {
        let mut p = setup();
        p.set_direction(Direction::E);
        p.set_accelerating(true);
        for _ in 0..100 {
            p.update(0.1);
        }
        assert!(p.at_horizontal_edge);
        assert!(p.momentum > 0.0);
        //at the edge the player stops at once instead of slowing down step by step
        p.set_accelerating(false);
        p.update(0.1);
        assert_eq!(p.momentum, 0.0);
    }

    //a player at the same place, but with another spec
    fn setup_with(spec: PlayerSpec) -> Player {
        let mut p = Player::headless(spec, [2, 2], [20.0, 20.0]);
        p.location = [10.0, 10.0];
        p
    }

    //how far the player moved to the right in 0.1 seconds
    fn distance_after_one_step(mut p: Player) -> f64 {
        p.set_direction(Direction::E);
        p.set_accelerating(true);
        p.update(0.1);
        p.location[0] - 10.0
    }

    #[test]
    fn other_spec_changes_the_speed() {
        let slow = distance_after_one_step(setup_with(PlayerSpec {
            speed: 5.0,
            ..PlayerSpec::witch()
        }));
        let fast = distance_after_one_step(setup_with(PlayerSpec {
            speed: 20.0,
            ..PlayerSpec::witch()
        }));
        assert!((fast - 4.0 * slow).abs() < 1e-9);
    }

    #[test]
    fn other_spec_changes_the_max_momentum() {
        let mut p = setup_with(PlayerSpec {
            max_momentum: 0.5,
            ..PlayerSpec::witch()
        });
        p.set_direction(Direction::E);
        p.set_accelerating(true);
        for _ in 0..10 {
            p.update(0.1);
        }
        //the momentum may overshoot by one step, but it does not grow to 1.0
        assert!(p.momentum < 0.7);
    }

    #[test]
    fn other_spec_changes_the_deceleration() {
        let momentum_after_release = |deceleration: f64| {
            let mut p = setup_with(PlayerSpec {
                deceleration,
                ..PlayerSpec::witch()
            });
            p.set_direction(Direction::E);
            p.set_accelerating(true);
            p.update(0.5);
            p.set_accelerating(false);
            p.update(0.1);
            p.momentum
        };
        assert!(momentum_after_release(4.0) < momentum_after_release(1.0));
    }
}
