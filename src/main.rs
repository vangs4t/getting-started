

use getting_started::App;
use glutin_window::OpenGL;
use piston::{ EventSettings, Events, RenderEvent, UpdateEvent, WindowSettings};

fn main() {
    let opengl = OpenGL::V3_3;


    let mut windos: glutin_window::GlutinWindow = WindowSettings::new("Defenders", (900,730))
    .graphics_api(opengl)
    .exit_on_esc(true)
    .build()
    .unwrap();

    let mut app = App::new(opengl);
    let mut events = Events::new(EventSettings::new());
    while let Some(e) = events.next(&mut windos) {
        if let Some(args) = e.render_args() {
            app.render(&args);
        }

        if let Some(args) = e.update_args() {
            app.update(&args);
        }
    }
}
