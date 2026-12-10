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
    pub x_shifts: Vec<f64>,
}

impl Background {
    pub fn new() -> Background {
        Background {
            levels: LAYER_FILES.iter().map(|name| assets::texture(name)).collect(),
            x_shifts: vec![0.0; LAYER_FILES.len()],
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

    ///This method will update the x value of the image location.
    ///Layer n moves n times faster than the first layer, which creates the parallax effect.
    pub fn update(&mut self) {
        for i in 0..self.levels.len() {
            let layer_number = (1 + i) as f64;
            self.x_shifts[i] -= BASE_SCROLL_SPEED * layer_number;
        }
        self.reset();
    }

    ///Every layer is drawn twice next to each other (see `Canvas`). When a layer has moved
    ///by its whole width, the second copy is exactly where the first one started,
    ///so it can jump back to 0.0 without any visible change.
    fn reset(&mut self) {
        let min = -self.get_width();
        for i in 0..self.levels.len() {
            if self.x_shifts[i] < min {
                self.x_shifts[i] = 0.0;
            }
        }
    }
}
