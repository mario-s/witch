use piston::input::*;
use rand::Rng;

use crate::game::projectile::{Projectile, FLIGHT_TIME};

//velocity of a figure
const OPPONENT_VELO: f64 = 30.0;
const PLAYER_VELO: f64 = 10.0;

//the player's momentum ranges from 0.0 (standing still) to MAX_MOMENTUM (full speed)
const MAX_MOMENTUM: f64 = 1.0;
//how fast the momentum decreases per second after a key was released
const DECELERATION: f64 = 2.0;
//below this value the momentum is set to 0.0
const MIN_MOMENTUM: f64 = 0.01;

//the opponent stops when only this fraction of its width is still visible
const OPPONENT_VISIBLE_FRACTION: u32 = 3;

//seconds the opponent waits after it reached its final position before the first throw
const FIRST_THROW_PAUSE: f64 = 1.0;
//the time between two throws is random within these seconds
const MIN_THROW_GAP: f64 = 0.5;
const MAX_THROW_GAP: f64 = 1.5;
//seconds the projectile is shown in the oponent's hand before it starts to fly
const HOLD_TIME: f64 = 0.5;

#[derive(Debug, PartialEq, Eq)]
enum Direction {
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

/// This controls the movements of the player and the opponent.
#[derive(Debug)]
pub struct Controller {
    pub player_location: [f64; 2],
    pub opponent_location: [f64; 2],
    /// The projectiles thrown by the opponent which are still on screen.
    pub projectiles: Vec<Projectile>,
    opponent_dimension: [u32; 2],
    projectile_dimension: [u32; 2],
    background_dimension: [f64; 2],
    //the player may move within these bounds, [x, y] each
    player_min: [f64; 2],
    player_max: [f64; 2],
    state: ButtonState,
    direction: Direction,
    //current speed factor of the player, see MAX_MOMENTUM
    momentum: f64,
    at_horizontal_edge: bool,
    at_vertical_edge: bool,
    //true when the opponent has reached its final position and may throw
    opponent_arrived: bool,
    //seconds until the next projectile appears in the hand of the opponent
    throw_countdown: f64,
    //seconds until the projectile in the hand of the opponent is thrown, None when it holds nothing
    hold_remaining: Option<f64>,
}

impl Controller {
    pub fn new(
        player_dimension: [u32; 2],
        opponent_dimension: [u32; 2],
        projectile_dimension: [u32; 2],
        background_dimension: [f64; 2],
    ) -> Controller {
        let loc = Controller::init_opponent_location(opponent_dimension, background_dimension);
        //the player location is its center, so the bounds are inset by half of the player's size
        let half_player = [player_dimension[0] as f64 / 2.0, player_dimension[1] as f64 / 2.0];
        Controller {
            player_location: [(background_dimension[0] / 2.0) - 50.0, background_dimension[1] / 2.0],
            opponent_location: loc,
            projectiles: Vec::new(),
            opponent_dimension,
            projectile_dimension,
            background_dimension,
            player_min: half_player,
            player_max: [
                background_dimension[0] - half_player[0],
                background_dimension[1] - half_player[1],
            ],
            state: ButtonState::Release,
            direction: Direction::None,
            momentum: 0.0,
            at_horizontal_edge: false,
            at_vertical_edge: false,
            opponent_arrived: false,
            throw_countdown: FIRST_THROW_PAUSE,
            hold_remaining: None,
        }
    }

    /// Puts the opponent back to its start location, right outside of the screen,
    /// and removes everything it has thrown.
    pub fn reset_opponent(&mut self) {
        self.opponent_location = Controller::init_opponent_location(self.opponent_dimension, self.background_dimension);
        self.projectiles.clear();
        self.opponent_arrived = false;
        self.throw_countdown = FIRST_THROW_PAUSE;
        self.hold_remaining = None;
    }

    /// Where the projectile is shown while the opponent holds it, None when the hand is empty.
    pub fn held_projectile_position(&self) -> Option<[f64; 2]> {
        self.hold_remaining.map(|_| self.throw_start())
    }

    fn init_opponent_location(opponent_dimension: [u32; 2], background_dimension: [f64; 2]) -> [f64; 2] {
        let opp_x = background_dimension[0] + opponent_dimension[0] as f64;
        [opp_x, background_dimension[1] / 2.0]
    }

    /// Handles a key press or release. Only a press changes the direction.
    pub fn key_event(&mut self, s: ButtonState, k: Key) {
        //state changed
        if self.state != s {
            self.state = s;
            //a press event
            if self.state == ButtonState::Press {
                self.change_direction(k)
            }
        }
    }

    fn change_direction(&mut self, k: Key) {
        self.direction = match k {
            Key::Up => Direction::N,
            Key::Down => Direction::S,
            Key::Left => Direction::W,
            Key::Right => Direction::E,
            Key::E => Direction::NE,
            Key::Q => Direction::NW,
            Key::D => Direction::SE,
            Key::A => Direction::SW,
            _ => Direction::None,
        };
    }

    /// Advances the game by `dt` seconds.
    pub fn time_event(&mut self, dt: f64) {
        match self.state {
            ButtonState::Press => {
                if self.momentum < MAX_MOMENTUM {
                    self.momentum += dt;
                }
            }
            ButtonState::Release => {
                if self.momentum > 0.0 {
                    self.slow_player_down(dt);
                }
            }
        }
        self.update_player_position();
        self.update_throwing(dt);
        self.update_opponent_position(dt);
        self.update_projectiles(dt);
    }

    //only after the opponent has arrived: when the countdown is over, the opponent throws
    //a projectile after HOLD_TIME passed
    fn update_throwing(&mut self, dt: f64) {
        if !self.opponent_arrived {
            return;
        }

        if let Some(remaining) = self.hold_remaining {
            if remaining - dt <= 0.0 {
                self.hold_remaining = None;
                self.throw();
            } else {
                self.hold_remaining = Some(remaining - dt);
            }
        }

        self.throw_countdown -= dt;
        if self.hold_remaining.is_none() && self.throw_countdown <= 0.0 {
            self.hold_remaining = Some(HOLD_TIME);
            self.throw_countdown = Controller::random_throw_gap();
        }
    }

    //the projectile leaves the lower end of the opponent, so it looks like it is thrown from the hand
    //it is moved to the left by half of its width, so that its end is in the hand
    fn throw_start(&self) -> [f64; 2] {
        let lower_end = self.opponent_dimension[1] as f64 / 2.0;
        let half_projectile = self.projectile_dimension[0] as f64 / 2.0;
        [self.opponent_location[0] - half_projectile, self.opponent_location[1] + lower_end]
    }

    //the projectile flies to where the player is now and does not follow the player afterwards
    fn throw(&mut self) {
        let projectile = Projectile::thrown(self.throw_start(), self.player_location, FLIGHT_TIME);
        self.projectiles.push(projectile);
    }

    fn random_throw_gap() -> f64 {
        rand::thread_rng().gen_range(MIN_THROW_GAP..=MAX_THROW_GAP)
    }

    //moves all projectiles and removes those which left the screen
    fn update_projectiles(&mut self, dt: f64) {
        let screen = self.background_dimension;
        let dimension = self.projectile_dimension;
        for projectile in self.projectiles.iter_mut() {
            projectile.update(dt);
        }
        self.projectiles.retain(|p| !p.is_out_of_screen(screen, dimension));
    }

    //decelerate the player
    fn slow_player_down(&mut self, dt: f64) {
        //decelerate when player is not at the edge
        if !self.at_vertical_edge && !self.at_horizontal_edge {
            let v = self.momentum - (dt * DECELERATION);
            //when it is smaller than a minimum we will set it to 0.0
            if v < MIN_MOMENTUM {
                self.momentum = 0.0;
            } else {
                self.momentum = v;
            }
        } else {
            //full stop
            self.momentum = 0.0;
        }
    }

    fn update_player_position(&mut self) {
        let (dx, dy) = self.direction.vector();
        if dx != 0.0 {
            self.move_horizontal(dx * PLAYER_VELO);
        }
        if dy != 0.0 {
            self.move_vertical(dy * PLAYER_VELO);
        }
    }

    fn move_horizontal(&mut self, velo: f64) {
        self.at_horizontal_edge = !self.move_player_along(0, velo);
    }

    fn move_vertical(&mut self, velo: f64) {
        self.at_vertical_edge = !self.move_player_along(1, velo);
    }

    /// Moves the player along one axis (0 = x, 1 = y), scaled by the current momentum.
    /// Returns false and does not move if the player would leave the frame.
    fn move_player_along(&mut self, axis: usize, velo: f64) -> bool {
        let next = self.player_location[axis] + (self.momentum * velo);
        if (self.player_min[axis]..=self.player_max[axis]).contains(&next) {
            self.player_location[axis] = next;
            true
        } else {
            false
        }
    }

    fn update_opponent_position(&mut self, dt: f64) {
        self.move_opponent_in(dt);
        self.follow_player(dt);
    }

    //moves the opponent from the right into the screen until only a part of it is visible
    fn move_opponent_in(&mut self, dt: f64) {
        let x = self.opponent_location[0] - (OPPONENT_VELO * dt);
        let visible_part = (self.opponent_dimension[0] / OPPONENT_VISIBLE_FRACTION) as f64;
        let min = self.background_dimension[0] - visible_part;
        if x >= min {
            self.opponent_location[0] = x;
        } else if !self.opponent_arrived {
            //the final position is reached, the pause before the first throw starts now
            self.opponent_arrived = true;
            self.throw_countdown = FIRST_THROW_PAUSE;
        }
    }

    //moves the opponent vertically towards the player
    fn follow_player(&mut self, dt: f64) {
        let opp_y = self.opponent_location[1];
        let diff = self.player_location[1] - opp_y;
        //check diff and move into the appropriate direction
        if diff > 0.0 {
            self.opponent_location[1] = opp_y + (OPPONENT_VELO * dt);
        } else if diff < 0.0 {
            self.opponent_location[1] = opp_y - (OPPONENT_VELO * dt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    //a controller with the player in the middle of a 20x20 background
    fn setup() -> Controller {
        let mut c = Controller::new([2, 2], [4, 4], [2, 2], [20.0, 20.0]);
        c.player_location = [10.0, 10.0];
        c
    }

    #[test]
    fn move_up() {
        let mut c = setup();
        c.key_event(ButtonState::Press, Key::Up);
        assert_eq!(c.direction, Direction::N);
    }

    #[test]
    fn move_down() {
        let mut c = setup();
        c.key_event(ButtonState::Press, Key::Down);
        assert_eq!(c.direction, Direction::S);
    }

    #[test]
    fn move_right() {
        let mut c = setup();
        c.key_event(ButtonState::Press, Key::Right);
        assert_eq!(c.direction, Direction::E);
    }

    #[test]
    fn move_left() {
        let mut c = setup();
        c.key_event(ButtonState::Press, Key::Left);
        assert_eq!(c.direction, Direction::W);
    }

    #[test]
    fn player_moves_right_while_key_is_pressed() {
        let mut c = setup();
        c.key_event(ButtonState::Press, Key::Right);
        c.time_event(0.1);
        assert!(c.player_location[0] > 10.0);
        assert_eq!(c.player_location[1], 10.0);
    }

    #[test]
    fn player_moves_diagonally() {
        let mut c = setup();
        c.key_event(ButtonState::Press, Key::E);
        c.time_event(0.1);
        assert!(c.player_location[0] > 10.0);
        assert!(c.player_location[1] < 10.0);
    }

    #[test]
    fn player_stays_within_the_frame() {
        let mut c = setup();
        c.key_event(ButtonState::Press, Key::Right);
        for _ in 0..100 {
            c.time_event(0.1);
        }
        assert!(c.player_location[0] <= c.player_max[0]);
        assert!(c.at_horizontal_edge);
    }

    #[test]
    fn player_slows_down_gradually_after_release() {
        let mut c = setup();
        c.key_event(ButtonState::Press, Key::Right);
        c.time_event(0.5);
        let momentum = c.momentum;
        let x = c.player_location[0];
        c.key_event(ButtonState::Release, Key::Right);
        c.time_event(0.1);
        //in open space the player is slower, but neither stopped nor standing still
        assert!(c.momentum > 0.0);
        assert!(c.momentum < momentum);
        assert!(c.player_location[0] > x);
    }

    #[test]
    fn reset_opponent_returns_to_start() {
        let mut c = setup();
        let start = c.opponent_location;
        c.update_opponent_position(0.1);
        assert!(c.opponent_location[0] < start[0]);
        c.reset_opponent();
        //right outside of the screen: background width + opponent width
        assert_eq!(c.opponent_location, [24.0, 10.0]);
        assert_eq!(c.opponent_location, start);
    }

    #[test]
    fn key_release_does_not_change_direction() {
        let mut c = setup();
        c.key_event(ButtonState::Press, Key::Right);
        c.key_event(ButtonState::Release, Key::Up);
        assert_eq!(c.direction, Direction::E);
    }

    #[test]
    fn momentum_reaches_zero_after_release() {
        let mut c = setup();
        c.key_event(ButtonState::Press, Key::Right);
        c.time_event(0.5);
        assert!(c.momentum > 0.0);
        c.key_event(ButtonState::Release, Key::Right);
        for _ in 0..100 {
            c.time_event(0.1);
        }
        assert_eq!(c.momentum, 0.0);
        //the player does not move any more
        let x = c.player_location[0];
        c.time_event(0.1);
        assert_eq!(c.player_location[0], x);
    }

    #[test]
    fn hitting_the_edge_stops_momentum() {
        let mut c = setup();
        c.key_event(ButtonState::Press, Key::Right);
        for _ in 0..100 {
            c.time_event(0.1);
        }
        assert!(c.at_horizontal_edge);
        assert!(c.momentum > 0.0);
        //at the edge the player stops at once instead of slowing down step by step
        c.key_event(ButtonState::Release, Key::Right);
        c.time_event(0.1);
        assert_eq!(c.momentum, 0.0);
    }

    #[test]
    fn opponent_follows_player_vertically() {
        let mut c = setup();
        c.player_location[1] = 5.0;
        c.update_opponent_position(0.008);
        assert!(c.opponent_location[0] >= 20.0);
        assert!(c.opponent_location[1] < 10.0);
        assert!(c.opponent_location[1] > 9.0);
    }

    #[test]
    fn opponent_stays_level_with_player_at_start() {
        let c = setup();
        assert!(c.opponent_location[0] >= 20.0);
        assert!(c.opponent_location[1] == 10.0);
    }

    //runs the game until the opponent has reached its final position
    fn run_until_arrived(c: &mut Controller) {
        for _ in 0..1000 {
            if c.opponent_arrived {
                return;
            }
            c.time_event(0.01);
        }
        panic!("the opponent never arrived");
    }

    #[test]
    fn no_projectile_before_opponent_arrived() {
        let mut c = setup();
        c.time_event(0.1);
        assert!(!c.opponent_arrived);
        assert!(c.projectiles.is_empty());
    }

    #[test]
    fn projectile_appears_one_second_after_arrival() {
        let mut c = setup();
        run_until_arrived(&mut c);
        for _ in 0..90 {
            c.time_event(0.01);
        }
        assert!(c.held_projectile_position().is_none());
        assert!(c.projectiles.is_empty());
        for _ in 0..20 {
            c.time_event(0.01);
        }
        assert!(c.held_projectile_position().is_some());
    }

    #[test]
    fn projectile_is_shown_for_half_a_second_before_it_flies() {
        let mut c = setup();
        run_until_arrived(&mut c);
        //1.1 seconds after the arrival the projectile is in the hand
        for _ in 0..110 {
            c.time_event(0.01);
        }
        assert!(c.held_projectile_position().is_some());
        assert!(c.projectiles.is_empty());
        //1.4 seconds: it is still held, the trajectory has not started
        for _ in 0..30 {
            c.time_event(0.01);
        }
        assert!(c.held_projectile_position().is_some());
        assert!(c.projectiles.is_empty());
        //1.7 seconds: it was thrown
        for _ in 0..30 {
            c.time_event(0.01);
        }
        assert_eq!(c.projectiles.len(), 1);
    }

    #[test]
    fn held_projectile_stays_in_the_hand_of_the_opponent() {
        let mut c = setup();
        run_until_arrived(&mut c);
        for _ in 0..110 {
            c.time_event(0.01);
        }
        assert_eq!(c.held_projectile_position(), Some(c.throw_start()));
    }

    #[test]
    fn throw_gap_is_between_half_and_one_and_a_half_seconds() {
        let mut min = f64::MAX;
        let mut max = f64::MIN;
        for _ in 0..1000 {
            let gap = Controller::random_throw_gap();
            min = min.min(gap);
            max = max.max(gap);
        }
        assert!(min >= MIN_THROW_GAP);
        assert!(max <= MAX_THROW_GAP);
        //the gap really varies
        assert!(max - min > 0.5);
    }

    #[test]
    fn projectile_starts_at_the_lower_left_end_of_the_opponent() {
        let mut c = setup();
        run_until_arrived(&mut c);
        c.throw();
        //the opponent is 4 pixels high and its location is its center;
        //the projectile is 2 pixels wide and moved to the left by half of that
        let expected = [c.opponent_location[0] - 1.0, c.opponent_location[1] + 2.0];
        assert_eq!(c.projectiles[0].position, expected);
    }

    #[test]
    fn thrown_projectile_keeps_its_trajectory() {
        let mut c = setup();
        run_until_arrived(&mut c);
        c.throw();
        //only the first projectile is looked at, further throws are pushed far away
        c.throw_countdown = 100.0;
        let x0 = c.projectiles[0].position[0];
        c.time_event(0.01);
        let step1 = c.projectiles[0].position[0] - x0;
        //the player moves away, the projectile must not care
        c.player_location = [2.0, 2.0];
        let x1 = c.projectiles[0].position[0];
        c.time_event(0.01);
        let step2 = c.projectiles[0].position[0] - x1;
        assert!((step1 - step2).abs() < 1e-9);
    }

    #[test]
    fn projectile_is_removed_outside_the_screen() {
        let mut c = setup();
        run_until_arrived(&mut c);
        c.throw();
        c.throw_countdown = 100.0;
        assert_eq!(c.projectiles.len(), 1);
        for _ in 0..500 {
            c.time_event(0.01);
        }
        assert!(c.projectiles.is_empty());
    }

    #[test]
    fn reset_opponent_clears_projectiles() {
        let mut c = setup();
        run_until_arrived(&mut c);
        c.throw();
        c.hold_remaining = Some(HOLD_TIME);
        c.reset_opponent();
        assert!(c.projectiles.is_empty());
        assert!(c.held_projectile_position().is_none());
        assert!(!c.opponent_arrived);
        assert_eq!(c.throw_countdown, FIRST_THROW_PAUSE);
    }
}
