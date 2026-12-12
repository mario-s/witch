use opengl_graphics::GlGraphics;
use piston::input::*;

use crate::game::opponent::Opponent;
use crate::game::player::{Direction, Player};

/// Brings the player and the opponent together: it passes the input to the player and lets the
/// opponent react to where the player is.
#[derive(Debug)]
pub struct Controller {
    pub player: Player,
    pub opponent: Opponent,
    //the state of the last key press or release
    state: ButtonState,
}

impl Controller {
    pub fn new(player: Player, opponent: Opponent) -> Controller {
        Controller {
            player,
            opponent,
            state: ButtonState::Release,
        }
    }

    /// Draws the opponent with everything it has thrown, relative to the transformation `mat`.
    pub fn draw_opponent(&self, mat: [[f64; 3]; 2], g: &mut GlGraphics) {
        self.opponent.draw(mat, g);
    }

    /// Draws the player, relative to the transformation `mat`.
    pub fn draw_player(&self, mat: [[f64; 3]; 2], g: &mut GlGraphics) {
        self.player.draw(mat, g);
    }

    /// Puts the opponent back to its start location and removes everything it has thrown.
    pub fn reset_opponent(&mut self) {
        self.opponent.reset();
    }

    /// Handles a key press or release. Only a press changes the direction.
    pub fn key_event(&mut self, s: ButtonState, k: Key) {
        //state changed
        if self.state != s {
            self.state = s;
            self.player.set_accelerating(s == ButtonState::Press);
            //a press event
            if s == ButtonState::Press {
                self.player.set_direction(direction_for(k));
            }
        }
    }

    /// Advances the game by `dt` seconds.
    pub fn time_event(&mut self, dt: f64) {
        self.player.update(dt);
        self.opponent.update(dt, self.player.location);
    }
}

//the direction which a key stands for
fn direction_for(k: Key) -> Direction {
    match k {
        Key::Up => Direction::N,
        Key::Down => Direction::S,
        Key::Left => Direction::W,
        Key::Right => Direction::E,
        Key::E => Direction::NE,
        Key::Q => Direction::NW,
        Key::D => Direction::SE,
        Key::A => Direction::SW,
        _ => Direction::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::opponent::OpponentSpec;
    use crate::game::player::PlayerSpec;

    //a controller with the player in the middle of a 20x20 background
    fn setup() -> Controller {
        let player = Player::headless(PlayerSpec::witch(), [2, 2], [20.0, 20.0]);
        let opponent = Opponent::headless(OpponentSpec::ape(), [4, 4], [2, 2], [20.0, 20.0]);
        let mut c = Controller::new(player, opponent);
        c.player.location = [10.0, 10.0];
        c
    }

    //presses the key and lets 0.1 seconds pass, returns how far the player moved in x and y
    fn move_with(key: Key) -> (f64, f64) {
        let mut c = setup();
        c.key_event(ButtonState::Press, key);
        c.time_event(0.1);
        (c.player.location[0] - 10.0, c.player.location[1] - 10.0)
    }

    #[test]
    fn keys_move_the_player_in_their_direction() {
        let (dx, dy) = move_with(Key::Up);
        assert!(dx == 0.0 && dy < 0.0);
        let (dx, dy) = move_with(Key::Down);
        assert!(dx == 0.0 && dy > 0.0);
        let (dx, dy) = move_with(Key::Left);
        assert!(dx < 0.0 && dy == 0.0);
        let (dx, dy) = move_with(Key::Right);
        assert!(dx > 0.0 && dy == 0.0);
    }

    #[test]
    fn diagonal_keys_move_the_player_diagonally() {
        let (dx, dy) = move_with(Key::E);
        assert!(dx > 0.0 && dy < 0.0);
        let (dx, dy) = move_with(Key::Q);
        assert!(dx < 0.0 && dy < 0.0);
        let (dx, dy) = move_with(Key::D);
        assert!(dx > 0.0 && dy > 0.0);
        let (dx, dy) = move_with(Key::A);
        assert!(dx < 0.0 && dy > 0.0);
    }

    #[test]
    fn key_release_does_not_change_direction() {
        let mut c = setup();
        c.key_event(ButtonState::Press, Key::Right);
        //the player needs some momentum, otherwise it would not move after the release
        c.time_event(0.5);
        let y = c.player.location[1];
        c.key_event(ButtonState::Release, Key::Up);
        c.time_event(0.1);
        //the player still slides to the right and not upwards
        assert!(c.player.location[0] > 10.0);
        assert_eq!(c.player.location[1], y);
    }

    #[test]
    fn unknown_key_stops_the_movement() {
        let mut c = setup();
        c.key_event(ButtonState::Press, Key::Right);
        c.key_event(ButtonState::Release, Key::Right);
        c.key_event(ButtonState::Press, Key::X);
        c.time_event(0.1);
        assert_eq!(c.player.location, [10.0, 10.0]);
    }

    #[test]
    fn releasing_the_key_makes_the_player_slow_down() {
        let mut c = setup();
        c.key_event(ButtonState::Press, Key::Right);
        c.time_event(0.5);
        c.key_event(ButtonState::Release, Key::Right);
        let x = c.player.location[0];
        c.time_event(0.1);
        let first = c.player.location[0] - x;
        c.time_event(0.1);
        let second = c.player.location[0] - x - first;
        assert!(first > 0.0);
        assert!(second < first);
    }

    #[test]
    fn time_event_updates_the_opponent() {
        let mut c = setup();
        let start = c.opponent.location;
        c.time_event(0.1);
        assert!(c.opponent.location[0] < start[0]);
    }

    #[test]
    fn opponent_follows_the_location_of_the_player() {
        let mut c = setup();
        c.player.location = [10.0, 5.0];
        c.time_event(0.008);
        assert!(c.opponent.location[1] < 10.0);
    }

    #[test]
    fn reset_opponent_returns_it_to_start() {
        let mut c = setup();
        let start = c.opponent.location;
        c.time_event(0.1);
        c.reset_opponent();
        assert_eq!(c.opponent.location, start);
    }
}
