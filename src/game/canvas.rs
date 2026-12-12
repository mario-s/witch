use graphics::*;
use opengl_graphics::{GlGraphics, GlyphCache, OpenGL, TextureSettings};
use piston::input::*;

use crate::game::assets;
use crate::game::background::Background;
use crate::game::controller::Controller;
use crate::game::sprite::*;
use crate::game::opponent::{Opponent, OpponentSpec};

const WHITE: [f32; 4] = [1.0; 4];
const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const TITLE: &str = "Witch Project";
const TITLE_SIZE: u32 = 40;
//half of the title's font size
const DESCRIPTION_SIZE: u32 = 20;
//horizontal offset of the title from the center of the screen
const TITLE_OFFSET_X: f64 = 30.0;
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
    player: Sprite,
    opponent: Sprite,
    projectile_image: Sprite,
    paused: bool,
}

impl Canvas {
    pub fn new(opengl: OpenGL) -> Canvas {
        let player = Sprite::new(WITCH);
        //to use a different opponent, only the spec has to be exchanged
        let spec = OpponentSpec::ape();
        let opponent = Sprite::new(spec.image);
        let projectile_image = Sprite::new(spec.projectile_image);

        let player_dim = player.get_dimension();
        let bg = Background::new();
        let bg_dim = bg.get_dimension();

        let opponent_state = Opponent::new(spec, opponent.get_dimension(), projectile_image.get_dimension(), bg_dim);
        let controller = Controller::new(player_dim, opponent_state, bg_dim);

        //the OpenGL context has to exist before the glyph textures are created
        let gl = GlGraphics::new(opengl);
        let glyphs = GlyphCache::new(
            assets::path("FreeSans.ttf"),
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
            projectile_image,
            paused: true,
        }
    }

    pub fn render(&mut self, r_arg: RenderArgs) {
        let background = &self.background;
        let controller = &self.controller;
        let glyphs = &mut self.glyphs;
        let player = &self.player;
        let opponent = &self.opponent;
        let projectile_image = &self.projectile_image;
        let paused = self.paused;

        self.gl.draw(r_arg.viewport(), |context, graphics| {
            clear(WHITE, graphics);
            let mat = context.transform;

            draw_background(background, mat, graphics);

            if paused {
                let [width, height] = background.get_dimension();
                draw_start_screen(glyphs, mat.trans(width / 2.0 + TITLE_OFFSET_X, height / 2.0), graphics);
            } else {
                //order maters: projectile first then the oponent so it looks like the oponent
                // is throwing the projectile
                if let Some(position) = controller.opponent.held_projectile_position() {
                    projectile_image.draw_at(position, mat, graphics);
                }
                for projectile in controller.opponent.projectiles.iter() {
                    projectile_image.draw_rotated_at(projectile.position, projectile.rotation, mat, graphics);
                }
                opponent.draw_at(controller.opponent.location, mat, graphics);
            }

            player.draw_at(controller.player_location, mat, graphics);
        });
    }

    /// True while the start screen is shown and the game is stopped.
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn update(&mut self, args: UpdateArgs) {
        self.background.update();
        if !self.is_paused() {
            self.controller.time_event(args.dt);
        }
    }

    /// Starts or stops the game when the `P` key is pressed; other buttons are ignored.
    pub fn toggle_pause(&mut self, b: Button) {
        if b == Button::Keyboard(Key::P) {
            self.paused = !self.paused;

            //the music is only audible while the game is paused
            if self.is_paused() {
                music::set_volume(music::MAX_VOLUME);
                self.controller.reset_opponent();
            } else {
                music::set_volume(music::MIN_VOLUME);
            }
        }
    }

    pub fn input(&mut self, s: ButtonState, k: Key) {
        if !self.is_paused() {
            self.controller.key_event(s, k);
        }
    }
}

/// Draws all background layers.
fn draw_background(background: &Background, mat: [[f64; 3]; 2], g: &mut GlGraphics) {
    let width = background.get_dimension()[0];
    for (texture, x_shift) in background.levels.iter().zip(background.x_shifts().iter()) {
        //append two images for a continues scrolling background
        image(texture, mat.trans(*x_shift, 0.0), g);
        image(texture, mat.trans(*x_shift + width, 0.0), g);
    }
}

/// Draws the title and below it the description of the controls.
/// `mat` is already translated to the top left corner of the title.
fn draw_start_screen(glyphs: &mut GlyphCache<'static>, mat: [[f64; 3]; 2], g: &mut GlGraphics) {
    draw_text(TITLE, TITLE_SIZE, glyphs, mat, g);

    for (i, line) in DESCRIPTION.iter().enumerate() {
        let y = DESCRIPTION_OFFSET + LINE_HEIGHT * i as f64;
        draw_text(line, DESCRIPTION_SIZE, glyphs, mat.trans(0.0, y), g);
    }
}

fn draw_text(line: &str, size: u32, glyphs: &mut GlyphCache<'static>, mat: [[f64; 3]; 2], g: &mut GlGraphics) {
    //a glyph which can not be drawn is not worth stopping the game, so the error is ignored on purpose
    let _ = text(BLACK, size, line, glyphs, mat, g);
}
