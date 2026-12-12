//! A thrown object, e.g. a banana. It only knows about physics, not about rendering.

//downward acceleration in pixels per second squared
const GRAVITY: f64 = 600.0;
//rotation around its own axis in degrees per second
const SPIN_SPEED: f64 = 360.0;
/// How long a projectile flies from the thrower to the point where the target was when it was thrown.
pub const FLIGHT_TIME: f64 = 1.2;

/// An object flying along a parabola, like a cannonball.
#[derive(Debug)]
pub struct Projectile {
    /// The center of the projectile.
    pub position: [f64; 2],
    velocity: [f64; 2],
    /// Rotation in degrees.
    pub rotation: f64,
}

impl Projectile {
    /// Throws a projectile from `from` so that it reaches `target` after `flight_time` seconds.
    /// The trajectory is fixed by the throw and never corrected afterwards.
    pub fn thrown(from: [f64; 2], target: [f64; 2], flight_time: f64) -> Projectile {
        let vx = (target[0] - from[0]) / flight_time;
        //y = y0 + vy * t + gravity / 2 * t^2, solved for vy at t = flight_time
        let vy = (target[1] - from[1] - 0.5 * GRAVITY * flight_time * flight_time) / flight_time;
        Projectile {
            position: from,
            velocity: [vx, vy],
            rotation: 0.0,
        }
    }

    /// Moves the projectile by `dt` seconds.
    pub fn update(&mut self, dt: f64) {
        self.velocity[1] += GRAVITY * dt;
        self.position[0] += self.velocity[0] * dt;
        self.position[1] += self.velocity[1] * dt;
        self.rotation += SPIN_SPEED * dt;
    }

    /// True when the projectile is completely left, right or below the screen.
    /// Above the screen does not count, because the projectile comes back down from there.
    pub fn is_out_of_screen(&self, screen: [f64; 2], dimension: [u32; 2]) -> bool {
        let half_width = dimension[0] as f64 / 2.0;
        let half_height = dimension[1] as f64 / 2.0;
        self.position[0] < -half_width
            || self.position[0] > screen[0] + half_width
            || self.position[1] > screen[1] + half_height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    //simulates the given seconds in small steps
    fn fly(p: &mut Projectile, seconds: f64) {
        let steps = 1000;
        for _ in 0..steps {
            p.update(seconds / steps as f64);
        }
    }

    #[test]
    fn projectile_reaches_target_after_flight_time() {
        let target = [200.0, 400.0];
        let mut p = Projectile::thrown([900.0, 300.0], target, FLIGHT_TIME);
        fly(&mut p, FLIGHT_TIME);
        assert!((p.position[0] - target[0]).abs() < 1.0);
        assert!((p.position[1] - target[1]).abs() < 1.0);
    }

    #[test]
    fn projectile_flies_in_an_arc() {
        let mut p = Projectile::thrown([900.0, 300.0], [200.0, 300.0], FLIGHT_TIME);
        let start_y = p.position[1];
        fly(&mut p, FLIGHT_TIME / 2.0);
        let top_y = p.position[1];
        fly(&mut p, FLIGHT_TIME / 2.0);
        let end_y = p.position[1];
        //first up (smaller y), then down again
        assert!(top_y < start_y);
        assert!(end_y > top_y);
    }

    #[test]
    fn projectile_keeps_its_horizontal_speed() {
        let mut p = Projectile::thrown([900.0, 300.0], [200.0, 300.0], FLIGHT_TIME);
        let x = p.position[0];
        p.update(0.1);
        let step1 = p.position[0] - x;
        p.update(0.1);
        let step2 = p.position[0] - x - step1;
        assert!((step1 - step2).abs() < 1e-9);
    }

    #[test]
    fn projectile_rotates() {
        let mut p = Projectile::thrown([900.0, 300.0], [200.0, 300.0], FLIGHT_TIME);
        p.update(0.1);
        assert!((p.rotation - SPIN_SPEED * 0.1).abs() < 1e-9);
    }

    #[test]
    fn projectile_leaves_screen() {
        let screen = [1000.0, 700.0];
        let size = [48, 48];
        let at = |x: f64, y: f64| Projectile {
            position: [x, y],
            velocity: [0.0, 0.0],
            rotation: 0.0,
        };
        assert!(!at(500.0, 300.0).is_out_of_screen(screen, size));
        assert!(at(-30.0, 300.0).is_out_of_screen(screen, size));
        assert!(at(1030.0, 300.0).is_out_of_screen(screen, size));
        assert!(at(500.0, 730.0).is_out_of_screen(screen, size));
        //above the screen the projectile is still on its way
        assert!(!at(500.0, -300.0).is_out_of_screen(screen, size));
    }
}
