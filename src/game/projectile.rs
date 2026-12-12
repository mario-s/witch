//! A thrown object. It only knows about physics, not about rendering.

/// How a projectile flies. Every opponent has its own.
#[derive(Debug, Clone, Copy)]
pub struct Trajectory {
    /// Downward acceleration in pixels per second squared. 0.0 gives a straight line.
    pub gravity: f64,
    /// How long it flies from the thrower to the point where the target was when it was thrown.
    pub flight_time: f64,
    /// Rotation around its own axis in degrees per second.
    pub spin_speed: f64,
}

/// An object flying along a parabola, like a cannonball.
#[derive(Debug)]
pub struct Projectile {
    /// The center of the projectile.
    pub position: [f64; 2],
    velocity: [f64; 2],
    /// Rotation in degrees.
    pub rotation: f64,
    trajectory: Trajectory,
}

impl Projectile {
    /// Throws a projectile from `from` so that it reaches `target` after `trajectory.flight_time` seconds.
    /// The trajectory is fixed by the throw and never corrected afterwards.
    pub fn thrown(from: [f64; 2], target: [f64; 2], trajectory: Trajectory) -> Projectile {
        let time = trajectory.flight_time;
        let vx = (target[0] - from[0]) / time;
        //y = y0 + vy * t + gravity / 2 * t^2, solved for vy at t = flight_time
        let vy = (target[1] - from[1] - 0.5 * trajectory.gravity * time * time) / time;
        Projectile {
            position: from,
            velocity: [vx, vy],
            rotation: 0.0,
            trajectory,
        }
    }

    /// Moves the projectile by `dt` seconds.
    pub fn update(&mut self, dt: f64) {
        let gravity = self.trajectory.gravity;
        self.position[0] += self.velocity[0] * dt;
        //constant acceleration: the distance uses the velocity at the start of the step plus
        //half of the acceleration, so the result is exact for any step size
        self.position[1] += self.velocity[1] * dt + 0.5 * gravity * dt * dt;
        self.velocity[1] += gravity * dt;
        self.rotation += self.trajectory.spin_speed * dt;
    }

    /// True when the projectile is completely left, right or below the screen, whatever its rotation.
    /// Above the screen does not count, because the projectile comes back down from there.
    pub fn is_out_of_screen(&self, screen: [f64; 2], dimension: [u32; 2]) -> bool {
        //a spinning sprite reaches up to half of its diagonal from its center, so it is kept
        //until no rotation can put any part of it back into view
        let radius = (dimension[0] as f64).hypot(dimension[1] as f64) / 2.0;
        self.position[0] < -radius
            || self.position[0] > screen[0] + radius
            || self.position[1] > screen[1] + radius
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRAJECTORY: Trajectory = Trajectory {
        gravity: 600.0,
        flight_time: 1.2,
        spin_speed: 360.0,
    };

    //simulates the given seconds in small steps
    fn fly(p: &mut Projectile, seconds: f64) {
        let steps = 1000;
        for _ in 0..steps {
            p.update(seconds / steps as f64);
        }
    }

    fn assert_at(p: &Projectile, target: [f64; 2]) {
        assert!((p.position[0] - target[0]).abs() < 1e-6, "x was {}", p.position[0]);
        assert!((p.position[1] - target[1]).abs() < 1e-6, "y was {}", p.position[1]);
    }

    #[test]
    fn projectile_reaches_target_after_flight_time() {
        let target = [200.0, 400.0];
        let mut p = Projectile::thrown([900.0, 300.0], target, TRAJECTORY);
        fly(&mut p, TRAJECTORY.flight_time);
        assert_at(&p, target);
    }

    #[test]
    fn projectile_reaches_target_with_game_sized_steps() {
        //the game updates about 60 times per second: 72 steps are 1.2 seconds
        let target = [200.0, 400.0];
        let mut p = Projectile::thrown([900.0, 300.0], target, TRAJECTORY);
        for _ in 0..72 {
            p.update(1.0 / 60.0);
        }
        assert_at(&p, target);
    }

    #[test]
    fn projectile_reaches_target_with_uneven_steps() {
        //the steps differ, but they sum up to the same 1.2 seconds
        let target = [200.0, 400.0];
        let mut p = Projectile::thrown([900.0, 300.0], target, TRAJECTORY);
        let steps = [0.01, 0.03, 0.02];
        for _ in 0..20 {
            for dt in steps.iter() {
                p.update(*dt);
            }
        }
        assert_at(&p, target);
    }

    #[test]
    fn projectile_flies_in_an_arc() {
        let mut p = Projectile::thrown([900.0, 300.0], [200.0, 300.0], TRAJECTORY);
        let start_y = p.position[1];
        fly(&mut p, TRAJECTORY.flight_time / 2.0);
        let top_y = p.position[1];
        fly(&mut p, TRAJECTORY.flight_time / 2.0);
        let end_y = p.position[1];
        //first up (smaller y), then down again
        assert!(top_y < start_y);
        assert!(end_y > top_y);
    }

    #[test]
    fn projectile_keeps_its_horizontal_speed() {
        let mut p = Projectile::thrown([900.0, 300.0], [200.0, 300.0], TRAJECTORY);
        let x = p.position[0];
        p.update(0.1);
        let step1 = p.position[0] - x;
        p.update(0.1);
        let step2 = p.position[0] - x - step1;
        assert!((step1 - step2).abs() < 1e-9);
    }

    #[test]
    fn projectile_rotates() {
        let mut p = Projectile::thrown([900.0, 300.0], [200.0, 300.0], TRAJECTORY);
        p.update(0.1);
        assert!((p.rotation - TRAJECTORY.spin_speed * 0.1).abs() < 1e-9);
    }

    #[test]
    fn projectile_leaves_screen() {
        let screen = [1000.0, 700.0];
        let size = [48, 48];
        let at = |x: f64, y: f64| Projectile {
            position: [x, y],
            velocity: [0.0, 0.0],
            rotation: 0.0,
            trajectory: TRAJECTORY,
        };
        assert!(!at(500.0, 300.0).is_out_of_screen(screen, size));
        assert!(at(-40.0, 300.0).is_out_of_screen(screen, size));
        assert!(at(1040.0, 300.0).is_out_of_screen(screen, size));
        assert!(at(500.0, 740.0).is_out_of_screen(screen, size));
        //above the screen the projectile is still on its way
        assert!(!at(500.0, -300.0).is_out_of_screen(screen, size));
    }

    #[test]
    fn rotated_projectile_is_kept_while_a_corner_is_still_visible() {
        let screen = [1000.0, 700.0];
        let size = [48, 48];
        //turned by 45 degrees, the corner of a 48x48 sprite reaches 33.9 pixels from its center
        let at = |x: f64, y: f64| Projectile {
            position: [x, y],
            velocity: [0.0, 0.0],
            rotation: 45.0,
            trajectory: TRAJECTORY,
        };
        //30 pixels left of the screen: the unrotated rectangle (24 pixels) is outside,
        //but the rotated corner still overlaps the screen
        assert!(!at(-30.0, 300.0).is_out_of_screen(screen, size));
        assert!(!at(1030.0, 300.0).is_out_of_screen(screen, size));
        assert!(!at(500.0, 730.0).is_out_of_screen(screen, size));
        //further away nothing can be seen any more
        assert!(at(-35.0, 300.0).is_out_of_screen(screen, size));
        assert!(at(1035.0, 300.0).is_out_of_screen(screen, size));
        assert!(at(500.0, 735.0).is_out_of_screen(screen, size));
    }
}
