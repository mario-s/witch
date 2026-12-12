//! The opponent which attacks the player by throwing projectiles.
//!
//! Everything which makes up the way an opponent attacks is part of its `OpponentSpec`: its
//! images, where a projectile starts, when it is thrown and how it flies. A different opponent
//! is therefore just a different spec, see `OpponentSpec::ape`.

use opengl_graphics::GlGraphics;
use rand::Rng;

use crate::game::projectile::{Projectile, Trajectory};
use crate::game::sprite::Sprite;

/// The data which describes one kind of opponent.
#[derive(Debug, Clone, Copy)]
pub struct OpponentSpec {
    /// File name of the opponent's image in `assets/icons`.
    pub image: &'static str,
    /// File name of the projectile's image in `assets/icons`.
    pub projectile_image: &'static str,
    /// Speed in pixels per second when moving in and following the player.
    pub speed: f64,
    /// The opponent stops when only this fraction of its width is still visible.
    pub visible_fraction: u32,
    /// Where the hand is, relative to the opponent's center, in fractions of the opponent's size.
    pub hand_offset: [f64; 2],
    /// Shift of the projectile relative to the hand, in fractions of the projectile's size.
    pub projectile_offset: [f64; 2],
    /// Seconds the opponent waits after it reached its final position before the first throw.
    pub first_throw_pause: f64,
    /// The pause between a throw and the next projectile appearing in the hand is random within
    /// these seconds. It does not run while the hand holds a projectile.
    pub min_throw_gap: f64,
    pub max_throw_gap: f64,
    /// Seconds the projectile is shown in the hand before it starts to fly.
    pub hold_time: f64,
    /// How the projectiles fly.
    pub trajectory: Trajectory,
}

impl OpponentSpec {
    /// The ape throws bananas from its lower end, moved half of a banana to the left,
    /// so that the end of the banana is in its hand.
    pub fn ape() -> OpponentSpec {
        OpponentSpec {
            image: "ape-44564.png",
            projectile_image: "banana.png",
            speed: 30.0,
            visible_fraction: 3,
            hand_offset: [0.0, 0.5],
            projectile_offset: [-0.5, 0.0],
            first_throw_pause: 1.0,
            min_throw_gap: 0.2,
            max_throw_gap: 1.5,
            hold_time: 0.5,
            trajectory: Trajectory {
                gravity: 600.0,
                flight_time: 1.2,
                spin_speed: 360.0,
            },
        }
    }
}

/// The state of an opponent: where it is, and what it has thrown.
#[derive(Debug)]
pub struct Opponent {
    spec: OpponentSpec,
    sprite: Sprite,
    projectile_sprite: Sprite,
    /// The center of the opponent.
    pub location: [f64; 2],
    /// The projectiles thrown by the opponent which are still on screen.
    pub projectiles: Vec<Projectile>,
    background_dimension: [f64; 2],
    //true when the opponent has reached its final position and may throw
    arrived: bool,
    //seconds until the next projectile appears in the hand of the opponent;
    //it only runs while the hand is empty
    throw_countdown: f64,
    //seconds until the projectile in the hand of the opponent is thrown, None when it holds nothing
    hold_remaining: Option<f64>,
}

impl Opponent {
    /// Creates the opponent in front of a background of the given size.
    /// It loads its own image and the image of its projectiles.
    pub fn new(spec: OpponentSpec, background_dimension: [f64; 2]) -> Opponent {
        Opponent::with_sprites(
            spec,
            Sprite::new(spec.image),
            Sprite::new(spec.projectile_image),
            background_dimension,
        )
    }

    /// Like `new`, but with image-less sprites of the given sizes, for unit tests.
    #[cfg(test)]
    pub fn headless(
        spec: OpponentSpec,
        dimension: [u32; 2],
        projectile_dimension: [u32; 2],
        background_dimension: [f64; 2],
    ) -> Opponent {
        Opponent::with_sprites(
            spec,
            Sprite::headless(dimension),
            Sprite::headless(projectile_dimension),
            background_dimension,
        )
    }

    fn with_sprites(
        spec: OpponentSpec,
        sprite: Sprite,
        projectile_sprite: Sprite,
        background_dimension: [f64; 2],
    ) -> Opponent {
        Opponent {
            spec,
            location: Opponent::init_location(sprite.get_dimension(), background_dimension),
            projectiles: Vec::new(),
            sprite,
            projectile_sprite,
            background_dimension,
            arrived: false,
            throw_countdown: spec.first_throw_pause,
            hold_remaining: None,
        }
    }

    /// Puts the opponent back to its start location, right outside of the screen,
    /// and removes everything it has thrown.
    pub fn reset(&mut self) {
        self.location = Opponent::init_location(self.sprite.get_dimension(), self.background_dimension);
        self.projectiles.clear();
        self.arrived = false;
        self.throw_countdown = self.spec.first_throw_pause;
        self.hold_remaining = None;
    }

    fn init_location(dimension: [u32; 2], background_dimension: [f64; 2]) -> [f64; 2] {
        let x = background_dimension[0] + dimension[0] as f64;
        [x, background_dimension[1] / 2.0]
    }

    /// Advances the opponent and everything it has thrown by `dt` seconds.
    pub fn update(&mut self, dt: f64, player_location: [f64; 2]) {
        //the projectiles which are already flying get the whole interval, a projectile which is
        //released during this interval is advanced by update_throwing for its part only
        self.update_projectiles(dt);
        self.update_throwing(dt, player_location);
        self.move_in(dt);
        self.follow_player(player_location, dt);
    }

    /// Draws the projectile in the hand, the flying projectiles and the opponent itself,
    /// relative to the transformation `mat`.
    pub fn draw(&self, mat: [[f64; 3]; 2], g: &mut GlGraphics) {
        //order matters: the projectiles first, then the opponent, so the opponent covers the end
        //of the projectile and it looks like the opponent holds it in its hand
        if let Some(position) = self.held_projectile_position() {
            self.projectile_sprite.draw_at(position, mat, g);
        }
        for projectile in self.projectiles.iter() {
            self.projectile_sprite.draw_rotated_at(projectile.position, projectile.rotation, mat, g);
        }
        self.sprite.draw_at(self.location, mat, g);
    }

    /// Where the projectile is shown while the opponent holds it, None when the hand is empty.
    pub fn held_projectile_position(&self) -> Option<[f64; 2]> {
        self.hold_remaining.map(|_| self.throw_start())
    }

    //only after the opponent has arrived: when the countdown is over, the opponent takes a
    //projectile in its hand and throws it after the hold time passed. The pause until the next
    //projectile starts with the throw and does not run while the hand is full.
    fn update_throwing(&mut self, dt: f64, player_location: [f64; 2]) {
        if !self.arrived {
            return;
        }

        //how long of this interval the hand was empty
        let mut empty_time = dt;

        if let Some(remaining) = self.hold_remaining {
            if remaining - dt > 0.0 {
                //still holding it
                self.hold_remaining = Some(remaining - dt);
                return;
            }

            self.hold_remaining = None;
            self.throw(player_location);
            //the opponent held the projectile until `remaining` seconds of this interval
            //passed, so it only flew for the rest; at the exact end it has not flown at all
            let flown = (dt - remaining).max(0.0);
            if let Some(thrown) = self.projectiles.last_mut() {
                thrown.update(flown);
            }
            //the pause until the next projectile starts now, with the rest of this interval
            self.throw_countdown = self.random_throw_gap();
            empty_time = flown;
        }

        self.throw_countdown -= empty_time;
        if self.throw_countdown <= 0.0 {
            self.hold_remaining = Some(self.spec.hold_time);
        }
    }

    //the projectile starts at the hand of the opponent, moved by its own offset,
    //so it looks like it is thrown from the hand
    fn throw_start(&self) -> [f64; 2] {
        [self.throw_start_along(0), self.throw_start_along(1)]
    }

    //the start of the projectile for one axis (0 = x, 1 = y)
    fn throw_start_along(&self, axis: usize) -> f64 {
        let hand = self.sprite.get_dimension()[axis] as f64 * self.spec.hand_offset[axis];
        let shift = self.projectile_sprite.get_dimension()[axis] as f64 * self.spec.projectile_offset[axis];
        self.location[axis] + hand + shift
    }

    //the projectile flies to where the player is now and does not follow the player afterwards
    fn throw(&mut self, player_location: [f64; 2]) {
        let projectile = Projectile::thrown(self.throw_start(), player_location, self.spec.trajectory);
        self.projectiles.push(projectile);
    }

    fn random_throw_gap(&self) -> f64 {
        rand::thread_rng().gen_range(self.spec.min_throw_gap..=self.spec.max_throw_gap)
    }

    //moves the flying projectiles and removes those which left the screen, however they are rotated
    fn update_projectiles(&mut self, dt: f64) {
        let screen = self.background_dimension;
        let dimension = self.projectile_sprite.get_dimension();
        for projectile in self.projectiles.iter_mut() {
            projectile.update(dt);
        }
        self.projectiles.retain(|p| !p.is_out_of_screen(screen, dimension));
    }

    //moves the opponent from the right into the screen until only a part of it is visible
    fn move_in(&mut self, dt: f64) {
        let x = self.location[0] - (self.spec.speed * dt);
        let visible_part = (self.sprite.get_dimension()[0] / self.spec.visible_fraction) as f64;
        let min = self.background_dimension[0] - visible_part;
        if x >= min {
            self.location[0] = x;
        } else if !self.arrived {
            //the final position is reached, the pause before the first throw starts now
            self.arrived = true;
            self.throw_countdown = self.spec.first_throw_pause;
        }
    }

    //moves the opponent vertically towards the player
    fn follow_player(&mut self, player_location: [f64; 2], dt: f64) {
        let y = self.location[1];
        let diff = player_location[1] - y;
        //check diff and move into the appropriate direction
        if diff > 0.0 {
            self.location[1] = y + (self.spec.speed * dt);
        } else if diff < 0.0 {
            self.location[1] = y - (self.spec.speed * dt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAYER: [f64; 2] = [10.0, 10.0];

    //an ape in front of a 20x20 background; the ape is 4x4 and its projectile 2x2 pixels
    fn setup() -> Opponent {
        Opponent::headless(OpponentSpec::ape(), [4, 4], [2, 2], [20.0, 20.0])
    }

    //runs the opponent until it has reached its final position
    fn run_until_arrived(o: &mut Opponent) {
        for _ in 0..1000 {
            if o.arrived {
                return;
            }
            o.update(0.01, PLAYER);
        }
        panic!("the opponent never arrived");
    }

    fn run(o: &mut Opponent, steps: u32) {
        for _ in 0..steps {
            o.update(0.01, PLAYER);
        }
    }

    #[test]
    fn reset_returns_to_start() {
        let mut o = setup();
        let start = o.location;
        o.update(0.1, PLAYER);
        assert!(o.location[0] < start[0]);
        o.reset();
        //right outside of the screen: background width + opponent width
        assert_eq!(o.location, [24.0, 10.0]);
        assert_eq!(o.location, start);
    }

    #[test]
    fn follows_player_vertically() {
        let mut o = setup();
        o.update(0.008, [10.0, 5.0]);
        assert!(o.location[0] >= 20.0);
        assert!(o.location[1] < 10.0);
        assert!(o.location[1] > 9.0);
    }

    #[test]
    fn stays_level_with_player_at_start() {
        let o = setup();
        assert!(o.location[0] >= 20.0);
        assert!(o.location[1] == 10.0);
    }

    #[test]
    fn no_projectile_before_opponent_arrived() {
        let mut o = setup();
        o.update(0.1, PLAYER);
        assert!(!o.arrived);
        assert!(o.projectiles.is_empty());
    }

    #[test]
    fn projectile_appears_one_second_after_arrival() {
        let mut o = setup();
        run_until_arrived(&mut o);
        run(&mut o, 90);
        assert!(o.held_projectile_position().is_none());
        assert!(o.projectiles.is_empty());
        run(&mut o, 20);
        assert!(o.held_projectile_position().is_some());
    }

    #[test]
    fn projectile_is_shown_for_half_a_second_before_it_flies() {
        let mut o = setup();
        run_until_arrived(&mut o);
        //1.1 seconds after the arrival the projectile is in the hand
        run(&mut o, 110);
        assert!(o.held_projectile_position().is_some());
        assert!(o.projectiles.is_empty());
        //1.4 seconds: it is still held, the trajectory has not started
        run(&mut o, 30);
        assert!(o.held_projectile_position().is_some());
        assert!(o.projectiles.is_empty());
        //1.7 seconds: it was thrown
        run(&mut o, 30);
        assert_eq!(o.projectiles.len(), 1);
    }

    #[test]
    fn held_projectile_stays_in_the_hand_of_the_opponent() {
        let mut o = setup();
        run_until_arrived(&mut o);
        run(&mut o, 110);
        assert_eq!(o.held_projectile_position(), Some(o.throw_start()));
    }

    #[test]
    fn throw_gap_is_between_half_and_one_and_a_half_seconds() {
        let o = setup();
        let mut min = f64::MAX;
        let mut max = f64::MIN;
        for _ in 0..1000 {
            let gap = o.random_throw_gap();
            min = min.min(gap);
            max = max.max(gap);
        }
        assert!(min >= 0.2);
        assert!(max <= 1.5);
        //the gap really varies
        assert!(max - min > 0.5);
    }

    #[test]
    fn projectile_starts_at_the_lower_left_end_of_the_ape() {
        let mut o = setup();
        run_until_arrived(&mut o);
        o.throw(PLAYER);
        //the ape is 4 pixels high and its location is its center;
        //the projectile is 2 pixels wide and moved to the left by half of that
        let expected = [o.location[0] - 1.0, o.location[1] + 2.0];
        assert_eq!(o.projectiles[0].position, expected);
    }

    #[test]
    fn thrown_projectile_keeps_its_trajectory() {
        let mut o = setup();
        run_until_arrived(&mut o);
        o.throw(PLAYER);
        //only the first projectile is looked at, further throws are pushed far away
        o.throw_countdown = 100.0;
        let x0 = o.projectiles[0].position[0];
        o.update(0.01, PLAYER);
        let step1 = o.projectiles[0].position[0] - x0;
        //the player moves away, the projectile must not care
        let x1 = o.projectiles[0].position[0];
        o.update(0.01, [2.0, 2.0]);
        let step2 = o.projectiles[0].position[0] - x1;
        assert!((step1 - step2).abs() < 1e-9);
    }

    #[test]
    fn projectile_is_removed_outside_the_screen() {
        let mut o = setup();
        run_until_arrived(&mut o);
        o.throw(PLAYER);
        o.throw_countdown = 100.0;
        assert_eq!(o.projectiles.len(), 1);
        run(&mut o, 500);
        assert!(o.projectiles.is_empty());
    }

    //an opponent which has arrived and holds a projectile for `remaining` more seconds
    fn setup_holding(remaining: f64) -> Opponent {
        let mut o = setup();
        o.arrived = true;
        o.hold_remaining = Some(remaining);
        //no further projectile appears during the test
        o.throw_countdown = 100.0;
        o
    }

    //where a projectile is, which was thrown by `o` at the player and flew for `seconds`
    fn thrown_and_flown(o: &Opponent, seconds: f64) -> Projectile {
        let mut p = Projectile::thrown(o.throw_start(), PLAYER, o.spec.trajectory);
        p.update(seconds);
        p
    }

    #[test]
    fn projectile_released_at_the_end_of_a_tick_has_not_flown_yet() {
        //0.5 is exact in floating point, so the hold ends exactly at the end of the tick
        let mut o = setup_holding(0.5);
        let start = o.throw_start();
        o.update(0.5, PLAYER);
        assert_eq!(o.projectiles.len(), 1);
        assert_eq!(o.projectiles[0].position, start);
        assert_eq!(o.projectiles[0].rotation, 0.0);
    }

    #[test]
    fn projectile_released_during_a_tick_only_flies_for_the_rest_of_it() {
        //held for 0.3 seconds of a 0.5 seconds tick, so it flew for 0.2 seconds
        let mut o = setup_holding(0.3);
        let expected = thrown_and_flown(&o, 0.2);
        o.update(0.5, PLAYER);
        assert_eq!(o.projectiles.len(), 1);
        assert!((o.projectiles[0].position[0] - expected.position[0]).abs() < 1e-9);
        assert!((o.projectiles[0].position[1] - expected.position[1]).abs() < 1e-9);
        assert!((o.projectiles[0].rotation - expected.rotation).abs() < 1e-9);
    }

    #[test]
    fn flying_projectiles_get_the_whole_tick() {
        let mut o = setup_holding(0.3);
        //a projectile which is already flying, and which started at the same place
        o.throw(PLAYER);
        let expected_old = thrown_and_flown(&o, 0.5);
        let expected_new = thrown_and_flown(&o, 0.2);
        o.update(0.5, PLAYER);
        assert_eq!(o.projectiles.len(), 2);
        assert!((o.projectiles[0].position[1] - expected_old.position[1]).abs() < 1e-9);
        assert!((o.projectiles[0].rotation - expected_old.rotation).abs() < 1e-9);
        assert!((o.projectiles[1].position[1] - expected_new.position[1]).abs() < 1e-9);
        assert!((o.projectiles[1].rotation - expected_new.rotation).abs() < 1e-9);
    }

    //an ape which throws as often as its spec allows: the hold time and the pause are 0.5 seconds
    fn setup_fast_thrower() -> Opponent {
        let spec = OpponentSpec {
            min_throw_gap: 0.5,
            max_throw_gap: 0.5,
            hold_time: 0.5,
            ..OpponentSpec::ape()
        };
        let mut o = Opponent::headless(spec, [4, 4], [2, 2], [20.0, 20.0]);
        run_until_arrived(&mut o);
        o
    }

    #[test]
    fn hand_is_empty_for_the_gap_after_a_throw() {
        let mut o = setup_fast_thrower();
        //run until the first projectile is thrown
        for _ in 0..1000 {
            if !o.projectiles.is_empty() {
                break;
            }
            o.update(0.01, PLAYER);
        }
        assert_eq!(o.projectiles.len(), 1);
        //count the time until the next projectile appears in the hand
        let mut empty_steps = 0;
        while o.held_projectile_position().is_none() {
            o.update(0.01, PLAYER);
            empty_steps += 1;
            assert!(empty_steps < 1000, "no further projectile appeared");
        }
        //the last step is the one in which it appears, so it does not count as empty
        let empty_time = (empty_steps - 1) as f64 * 0.01;
        //at least the gap, with a tolerance of two steps
        assert!(empty_time >= 0.5 - 0.02, "the hand was empty for only {} seconds", empty_time);
    }

    #[test]
    fn gap_does_not_run_while_the_projectile_is_held() {
        let mut o = setup_holding(0.5);
        o.throw_countdown = 0.2;
        o.update(0.3, PLAYER);
        //still held, and the pause has not started to run
        assert!(o.held_projectile_position().is_some());
        assert_eq!(o.throw_countdown, 0.2);
    }

    #[test]
    fn gap_starts_with_the_throw() {
        let mut o = setup_holding(0.1);
        o.update(0.1, PLAYER);
        assert_eq!(o.projectiles.len(), 1);
        assert!(o.held_projectile_position().is_none());
        //the exact end of the hold: the whole gap is still to come
        assert!(o.throw_countdown >= o.spec.min_throw_gap);
        assert!(o.throw_countdown <= o.spec.max_throw_gap);
    }

    #[test]
    fn reset_clears_projectiles() {
        let mut o = setup();
        run_until_arrived(&mut o);
        o.throw(PLAYER);
        o.hold_remaining = Some(o.spec.hold_time);
        o.reset();
        assert!(o.projectiles.is_empty());
        assert!(o.held_projectile_position().is_none());
        assert!(!o.arrived);
        assert_eq!(o.throw_countdown, o.spec.first_throw_pause);
    }

    #[test]
    fn other_spec_changes_the_start_position() {
        //the hand is on the right side, and the projectile is not shifted
        let spec = OpponentSpec {
            hand_offset: [0.5, 0.0],
            projectile_offset: [0.0, 0.0],
            ..OpponentSpec::ape()
        };
        let mut o = Opponent::headless(spec, [4, 4], [2, 2], [20.0, 20.0]);
        run_until_arrived(&mut o);
        o.throw(PLAYER);
        assert_eq!(o.projectiles[0].position, [o.location[0] + 2.0, o.location[1]]);
    }

    #[test]
    fn other_spec_changes_the_timing() {
        let spec = OpponentSpec {
            first_throw_pause: 2.0,
            ..OpponentSpec::ape()
        };
        let mut o = Opponent::headless(spec, [4, 4], [2, 2], [20.0, 20.0]);
        run_until_arrived(&mut o);
        //after 1.5 seconds the ape would have a projectile in its hand, this one has not
        run(&mut o, 150);
        assert!(o.held_projectile_position().is_none());
        run(&mut o, 60);
        assert!(o.held_projectile_position().is_some());
    }

    #[test]
    fn spec_without_gravity_flies_straight() {
        let spec = OpponentSpec {
            trajectory: Trajectory {
                gravity: 0.0,
                flight_time: 1.0,
                spin_speed: 0.0,
            },
            ..OpponentSpec::ape()
        };
        let mut o = Opponent::headless(spec, [4, 4], [2, 2], [20.0, 20.0]);
        run_until_arrived(&mut o);
        o.throw([5.0, 5.0]);
        o.throw_countdown = 100.0;
        let start = o.projectiles[0].position;
        o.update(0.1, [5.0, 5.0]);
        let first = o.projectiles[0].position;
        o.update(0.1, [5.0, 5.0]);
        let second = o.projectiles[0].position;
        //the same step twice in a row, in a straight line, and without any rotation
        assert!((first[0] - start[0] - (second[0] - first[0])).abs() < 1e-9);
        assert!((first[1] - start[1] - (second[1] - first[1])).abs() < 1e-9);
        assert_eq!(o.projectiles[0].rotation, 0.0);
    }
}
