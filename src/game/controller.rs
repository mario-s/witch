use piston::input::*;

//velocity of a figure
const OPPONENT_VELO: f64 = 30.0;
const PLAYER_VELO: f64 = 10.0;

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

/// This controls the movements of the character
#[derive(Debug)]
pub struct Controller {
    pub player_location: [f64; 2],
    pub opponent_location: [f64; 2],
    opponent_dimension: [u32; 2],
    background_dimension: [f64; 2],
    left_top: [f64; 2],
    right_bottom: [f64; 2],
    state: ButtonState,
    direction: Direction,
    momentum: f64,
    at_horizontal_edge: bool,
    at_vertical_edge: bool,
}

impl Controller {

    pub fn new(
        player_dimension: [u32; 2],
        opponent_dimension: [u32; 2],
        background_dimension: [f64; 2],
    ) -> Controller {
        let loc = Controller::init_opponent_location(opponent_dimension, background_dimension);
        Controller {
            player_location: [(background_dimension[0] / 2.0) - 50.0, background_dimension[1] / 2.0],
            opponent_location: loc,
            opponent_dimension,
            background_dimension,
            left_top: [player_dimension[0] as f64 / 2.0, player_dimension[1] as f64 / 2.0],
            right_bottom: [background_dimension[0] - player_dimension[0] as f64 / 2.0, background_dimension[1] - player_dimension[1] as f64 / 2.0],
            state: ButtonState::Release,
            direction: Direction::None,
            momentum: 0.0,
            at_horizontal_edge: false,
            at_vertical_edge: false,
        }
    }

    pub fn reset_opponent(&mut self) {
        self.opponent_location = Controller::init_opponent_location(self.opponent_dimension, self.background_dimension);
    }

    fn init_opponent_location(opponent_dimension: [u32; 2], background_dimension: [f64; 2]) -> [f64; 2] {
        let opp_x = background_dimension[0] + opponent_dimension[0] as f64;
        [opp_x, background_dimension[1] / 2.0]
    }

    pub fn key_event(&mut self, s: ButtonState, k: Key) {
        //state changed
        if self.state != s {
            //println!("new state: {:?}", s);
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

    pub fn time_event(&mut self, dt: f64) {
        match self.state {
            ButtonState::Press => {
                if self.momentum < 1.0 {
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
        self.update_opponent_position(dt);
    }

    //decelarate the player
    fn slow_player_down(&mut self, dt: f64) {
        //decelerate when player is not at the edge
        if !self.at_vertical_edge && !self.at_horizontal_edge {
            let v = self.momentum - (dt * 2.0);
            //when it is smaller than a minimum we will set it to 0.0
            if v < 0.01 {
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
        match self.direction {
            Direction::N => self.move_vertical(-PLAYER_VELO),
            Direction::S => self.move_vertical(PLAYER_VELO),
            Direction::W => self.move_horizontal(-PLAYER_VELO),
            Direction::E => self.move_horizontal(PLAYER_VELO),
            Direction::NE => {
                self.move_horizontal(PLAYER_VELO);
                self.move_vertical(-PLAYER_VELO);
            }
            Direction::NW => {
                self.move_horizontal(-PLAYER_VELO);
                self.move_vertical(-PLAYER_VELO);
            }
            Direction::SE => {
                self.move_horizontal(PLAYER_VELO);
                self.move_vertical(PLAYER_VELO);
            }
            Direction::SW => {
                self.move_horizontal(-PLAYER_VELO);
                self.move_vertical(PLAYER_VELO);
            }
            _ => {}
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
        if self.in_frame(next, self.left_top[axis], self.right_bottom[axis]) {
            self.player_location[axis] = next;
            true
        } else {
            false
        }
    }

    fn in_frame(&self, next: f64, min: f64, max: f64) -> bool {
        next >= min && next <= max
    }

    fn update_opponent_position(&mut self, dt: f64) {
        self.move_opponent_in(dt);
        self.followed_by_opponent(dt);
    }

    fn move_opponent_in(&mut self, dt: f64) {
        let x = self.opponent_location[0] - (OPPONENT_VELO * dt);
        let min = self.background_dimension[0] - (self.opponent_dimension[0] / 3) as f64;
        if x >=  min {
            self.opponent_location[0] = x;
        }
    }

    fn followed_by_opponent(&mut self, dt: f64) {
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

    fn setup() -> Controller {
        Controller::new([2, 2], [4, 4], [20.0, 20.0])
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
    fn time_event() {
        let mut c = setup();
        c.key_event(ButtonState::Press, Key::Right);
        c.time_event(0.1);
        assert!(c.player_location[0] != 0.0);
    }

    #[test]
    fn update_opponent_position() {
        let mut c = setup();
        c.player_location[1] = 5.0;
        c.update_opponent_position(0.008);
        assert!(c.opponent_location[0] >= 20.0);
        assert!(c.opponent_location[1] < 10.0);
        assert!(c.opponent_location[1] > 9.0);
    }

    #[test]
    fn no_vertical_opponent_movement() {
        let c = setup();
        assert!(c.opponent_location[0] >= 20.0);
        assert!(c.opponent_location[1] == 10.0);
    }
}
