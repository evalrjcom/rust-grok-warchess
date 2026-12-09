use fltk::{
    app, enums::*, prelude::*, window::GlWindow,
};
use std::cell::RefCell;
use std::rc::Rc;

const WIDTH: i32 = 1200;
const HEIGHT: i32 = 800;

#[derive(Clone, Copy, PartialEq)]
enum Theme {
    Military,
    Robots,
}

struct GameState {
    theme: Theme,
    // TODO: chess::Board, selected square, animations, etc.
}

fn main() {
    let app = app::App::default();
    let mut wind = GlWindow::new(100, 100, WIDTH, HEIGHT, "Grok War Chess 3D");
    wind.set_mode(Mode::Opengl3);

    let state = Rc::new(RefCell::new(GameState { theme: Theme::Military }));

    wind.draw(move |_| {
        // TODO: OpenGL 3D board + pieces based on theme
        // Draw chessboard, load models or procedural pieces
        // Animate attacks for captures
        unsafe {
            gl::ClearColor(0.1, 0.1, 0.15, 1.0);
            gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
            // Setup camera, draw board, pieces...
        }
    });

    wind.end();
    wind.show();

    // TODO: mouse handling for moves, theme switcher UI, move validation with chess crate
    // Highlight legal moves, play attack animations

    app.run().unwrap();
}
