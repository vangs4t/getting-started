extern crate glutin_window;
extern crate graphics;
extern crate opengl_graphics;
extern crate piston;


use graphics::{Context, Rectangle, Transformed, color::{BLACK, RED}, rectangle};
use opengl_graphics::{GlGraphics, OpenGL};
use piston::{Button, Key, input::{RenderArgs,UpdateArgs}, keyboard};

pub struct App {
    gl: GlGraphics, // OpenGL drawing backend.
    rotation: f64,  // Rotation for the square.
}

impl App {
    pub fn new(opengl: OpenGL) -> App {
        App {
            gl: GlGraphics::new(opengl),
            rotation: 0.0,
        }
    }
    
    pub fn render(&mut self, args: &RenderArgs) {
        use graphics::*;


        let square = rectangle::square(0.0, 0.0, 50.0);
        let rotation = self.rotation;
        let (x, y) = (args.window_size[0] / 2.0, args.window_size[1] / 2.0);
            

        self.gl.draw(args.viewport(), |c, gl| {
            // Clear the screen.
            clear(BLACK, gl);

            let transform = c
                .transform
                .trans(x, y)
                .rot_rad(rotation)
                .trans(-25.0, -25.0);

            // Draw a box rotating around the middle of the screen.
            rectangle(RED, square, transform, gl);
        });
    }

    pub fn update(&mut self, args: &UpdateArgs) {
        // Rotate 2 radians per second.
        self.rotation += 5.0 * args.dt;
    }
    pub fn input(&mut self, button: &Button){
        if let Button::Keyboard(key) = *button{

        }
    }
}

const UNIT_MOVE: u32 = 5;

pub struct Game{
    player: (u32, u32)
}

impl Game {
    pub fn input(&mut self, button: &Button){
        if let Button::Keyboard(key) = *button{
            match key {
                Key::Up => self.player.1 -= UNIT_MOVE,
                Key::Down => self.player.1 += UNIT_MOVE,
                Key::Left => self.player.0 -= UNIT_MOVE,
                Key::Right => self.player.0 += UNIT_MOVE,
                Key::Space => (),
                _ => ()
            }
        }
    }
}

pub trait GameObject {
    fn renders(&self, ctxt: &Context, gl: &mut GlGraphics);
    fn update(&mut self, _ :f64){

    }
}

impl GameObject for Game {
    fn renders(&self, ctxt: &Context, gl: &mut GlGraphics) {
        let square = rectangle::square(0.0, 0.0, 50.0);

        let transform = ctxt.transform.trans(self.player.0 as f64, self.player.1 as f64);

        rectangle(RED, square, transform, gl);
    }
}

