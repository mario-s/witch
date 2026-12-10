use crate::game::assets;
use graphics::ImageSize;
use opengl_graphics::Texture;

//the layers from the farthest (sky) to the nearest (mist)
const LAYER_FILES: [&str; 10] = [
    "10_Sky.png",
    "09_Forest.png",
    "08_Forest.png",
    "07_Forest.png",
    "06_Forest.png",
    "05_Particles.png",
    "04_Forest.png",
    "03_Particles.png",
    "02_Bushes.png",
    "01_Mist.png",
];

//pixels per update which the farthest layer moves; every nearer layer moves faster
const BASE_SCROLL_SPEED: f64 = 0.05;

pub struct Background {
    pub levels: Vec<Texture>,
    scroller: Scroller,
}

impl Background {
    pub fn new() -> Background {
        let levels: Vec<Texture> = LAYER_FILES.iter().map(|name| assets::texture(name)).collect();
        let width = levels[0].get_width() as f64;
        Background {
            levels,
            scroller: Scroller::new(LAYER_FILES.len(), width),
        }
    }

    pub fn get_dimension(&self) -> [f64; 2] {
        [self.get_width(), self.get_height()]
    }

    fn get_width(&self) -> f64 {
        self.levels[0].get_width() as f64
    }

    fn get_height(&self) -> f64 {
        self.levels[0].get_height() as f64
    }

    /// The current x location of every layer.
    pub fn x_shifts(&self) -> &[f64] {
        &self.scroller.x_shifts
    }

    pub fn update(&mut self) {
        self.scroller.update();
    }
}

/// The scrolling logic of the layers, without any images, so that it can be tested.
struct Scroller {
    x_shifts: Vec<f64>,
    //width of one layer
    width: f64,
}

impl Scroller {
    fn new(layer_count: usize, width: f64) -> Scroller {
        Scroller {
            x_shifts: vec![0.0; layer_count],
            width,
        }
    }

    ///This method will update the x value of the image location.
    ///Layer n moves n times faster than the first layer, which creates the parallax effect.
    fn update(&mut self) {
        for i in 0..self.x_shifts.len() {
            let layer_number = (1 + i) as f64;
            self.x_shifts[i] -= BASE_SCROLL_SPEED * layer_number;
        }
        self.reset();
    }

    ///Every layer is drawn twice next to each other (see `Canvas`). When a layer has moved
    ///by its whole width, the second copy is exactly where the first one started,
    ///so it can jump back to 0.0 without any visible change.
    fn reset(&mut self) {
        let min = -self.width;
        for i in 0..self.x_shifts.len() {
            if self.x_shifts[i] < min {
                self.x_shifts[i] = 0.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> Scroller {
        Scroller::new(3, 100.0)
    }

    #[test]
    fn all_layers_start_at_zero() {
        let s = setup();
        assert_eq!(s.x_shifts, vec![0.0, 0.0, 0.0]);
    }

    #[test]
    fn layers_move_at_different_speeds() {
        let mut s = setup();
        s.update();
        //layer 2 moves twice and layer 3 three times as far as layer 1
        assert!((s.x_shifts[0] + BASE_SCROLL_SPEED).abs() < 1e-9);
        assert!((s.x_shifts[1] - 2.0 * s.x_shifts[0]).abs() < 1e-9);
        assert!((s.x_shifts[2] - 3.0 * s.x_shifts[0]).abs() < 1e-9);
    }

    #[test]
    fn layer_wraps_after_one_width() {
        let mut s = setup();
        s.x_shifts[0] = -100.0;
        s.update();
        assert_eq!(s.x_shifts[0], 0.0);
    }

    #[test]
    fn layer_does_not_wrap_early() {
        let mut s = setup();
        s.x_shifts[0] = -99.0;
        s.update();
        assert!(s.x_shifts[0] < -99.0);
        assert!(s.x_shifts[0] > -100.0);
    }
}
