use graphics::*;
use opengl_graphics::{GlGraphics, GlyphCache, OpenGL, TextureSettings};
use piston::input::*;

use crate::game::assets::Assets;
use crate::game::background::Background;
use crate::game::controller::Controller;
use crate::game::figures::*;

const WHITE: [f32; 4] = [1.0; 4];
const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const TITLE: &str = "Witch Project";
const TITLE_SIZE: u32 = 40;
//half of the title's font size
const DESCRIPTION_SIZE: u32 = 20;
//distance between the title and the first line of the description
const DESCRIPTION_OFFSET: f64 = 60.0;
const LINE_HEIGHT: f64 = 25.0;
const DESCRIPTION: [&str; 3] = [
    "P: start / stop",
    "Arrow keys: move",
    "Q, E, A, D: move diagonally",
];

/// The user interface which renders the game, characters, background, etc.
pub struct Canvas {
    gl: GlGraphics,
    background: Background,
    controller: Controller,
    glyphs: GlyphCache<'static>,
    player: Player,
    opponent: Player,
    pub pause: bool,
}

impl Canvas {
    pub fn new(opengl: OpenGL) -> Canvas {
        let player = Player::new(WITCH);
        let opponent = Player::new(APE);

        let player_dim = player.get_dimension();
        let opponent_dim = opponent.get_dimension();
        let bg = Background::new();
        let bg_dim = bg.get_dimension();

        let controller = Controller::new(player_dim, opponent_dim, bg_dim);

        //the OpenGL context has to exist before the glyph textures are created
        let gl = GlGraphics::new(opengl);
        let glyphs = GlyphCache::new(
            Assets::assets("FreeSans.ttf"),
            (),
            TextureSettings::new(),
        )
        .unwrap();

        Canvas {
            gl,
            background: bg,
            controller,
            glyphs,
            player,
            opponent,
            pause: true,
        }
    }

    pub fn render(&mut self, r_arg: RenderArgs) {
        let background = &self.background;
        let controller = &self.controller;
        let glyphs = &mut self.glyphs;
        let player = &self.player;
        let opponent = &self.opponent;
        let pause = self.pause;

        self.gl.draw(r_arg.viewport(), |context, graphics| {
            clear(WHITE, graphics);
            let mat = context.transform;

            draw_background(background, mat, graphics);

            if pause {
                let [width, height] = background.get_dimension();
                draw_start_screen(glyphs, mat.trans(width / 2.0 + 30.0, height / 2.0), graphics);
            } else {
                opponent.draw_at(controller.opponent_location, mat, graphics);
            }

            player.draw_at(controller.player_location, mat, graphics);
        });
    }

    pub fn update(&mut self, args: UpdateArgs) {
        self.background.update();
        if !self.pause {
            self.controller.time_event(args.dt);
        }
    }

    pub fn toggle(&mut self, b: Button) {
        if b == Button::Keyboard(Key::P) {
            self.pause = !self.pause;

            //the music is only audible while the game is paused
            if self.pause {
                music::set_volume(music::MAX_VOLUME);
                self.controller.reset_opponent();
            } else {
                music::set_volume(music::MIN_VOLUME);
            }
        }
    }

    pub fn input(&mut self, s: ButtonState, k: Key) {
        if !self.pause {
            self.controller.key_event(s, k);
        }
    }
}

/// Draws all background layers.
fn draw_background(background: &Background, mat: [[f64; 3]; 2], g: &mut GlGraphics) {
    let width = background.get_dimension()[0];
    for (texture, x_shift) in background.levels.iter().zip(background.x_shifts.iter()) {
        //append two images for a continues scrolling background
        image(texture, mat.trans(*x_shift, 0.0), g);
        image(texture, mat.trans(*x_shift + width, 0.0), g);
    }
}

/// Draws the title and below it the description of the controls.
/// `mat` is already translated to the top left corner of the title.
#[allow(unused_must_use)]
fn draw_start_screen(glyphs: &mut GlyphCache<'static>, mat: [[f64; 3]; 2], g: &mut GlGraphics) {
    text(BLACK, TITLE_SIZE, TITLE, glyphs, mat, g);

    for (i, line) in DESCRIPTION.iter().enumerate() {
        let y = DESCRIPTION_OFFSET + LINE_HEIGHT * i as f64;
        text(BLACK, DESCRIPTION_SIZE, line, glyphs, mat.trans(0.0, y), g);
    }
}
