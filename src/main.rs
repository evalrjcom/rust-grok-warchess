use chess::{Board, Color, Piece, Square};
use fltk::{
    app, button::Button, enums::*, prelude::*, window::{GlWindow, Window},
};
use gl::types::*;
use std::cell::RefCell;
use std::rc::Rc;

const WIDTH: i32 = 1280;
const HEIGHT: i32 = 800;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Theme {
    Military,
    Robots,
}

struct GameState {
    board: Board,
    theme: Theme,
    selected: Option<Square>,
    legal_moves: Vec<Square>,
}

fn square_to_coords(sq: Square) -> (f32, f32) {
    let file = sq.get_file().to_index() as f32;
    let rank = sq.get_rank().to_index() as f32;
    (file - 3.5, rank - 3.5)
}

fn draw_board_and_pieces(state: &GameState) {
    unsafe {
        gl::ClearColor(0.08, 0.08, 0.12, 1.0);
        gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        gl::Enable(gl::DEPTH_TEST);
        gl::MatrixMode(gl::PROJECTION);
        gl::LoadIdentity();
        gl::Ortho(-5.0, 5.0, -4.0, 4.0, -10.0, 10.0);
        gl::MatrixMode(gl::MODELVIEW);
        gl::LoadIdentity();
        gl::Rotatef(25.0, 1.0, 0.0, 0.0);
        gl::Rotatef(-30.0, 0.0, 1.0, 0.0);

        // Draw chessboard squares
        for rank in 0..8 {
            for file in 0..8 {
                let dark = (rank + file) % 2 == 0;
                if dark {
                    gl::Color3f(0.25, 0.22, 0.18);
                } else {
                    gl::Color3f(0.75, 0.70, 0.62);
                }
                let x = file as f32 - 3.5;
                let y = rank as f32 - 3.5;
                gl::Begin(gl::QUADS);
                gl::Vertex3f(x - 0.48, y - 0.48, 0.0);
                gl::Vertex3f(x + 0.48, y - 0.48, 0.0);
                gl::Vertex3f(x + 0.48, y + 0.48, 0.0);
                gl::Vertex3f(x - 0.48, y + 0.48, 0.0);
                gl::End();
            }
        }

        // Highlight selected and legal moves
        if let Some(sel) = state.selected {
            let (x, y) = square_to_coords(sel);
            gl::Color4f(0.2, 0.8, 0.3, 0.6);
            gl::Begin(gl::QUADS);
            gl::Vertex3f(x - 0.45, y - 0.45, 0.01);
            gl::Vertex3f(x + 0.45, y - 0.45, 0.01);
            gl::Vertex3f(x + 0.45, y + 0.45, 0.01);
            gl::Vertex3f(x - 0.45, y + 0.45, 0.01);
            gl::End();
        }
        for &mv in &state.legal_moves {
            let (x, y) = square_to_coords(mv);
            gl::Color4f(0.3, 0.6, 1.0, 0.5);
            gl::Begin(gl::QUADS);
            gl::Vertex3f(x - 0.3, y - 0.3, 0.02);
            gl::Vertex3f(x + 0.3, y - 0.3, 0.02);
            gl::Vertex3f(x + 0.3, y + 0.3, 0.02);
            gl::Vertex3f(x - 0.3, y + 0.3, 0.02);
            gl::End();
        }

        // Draw pieces as simple cubes (theme affects color)
        for rank in 0..8 {
            for file in 0..8 {
                let sq = Square::make_square(
                    chess::Rank::from_index(rank),
                    chess::File::from_index(file),
                );
                if let Some(piece) = state.board.piece_on(sq) {
                    let color = state.board.color_on(sq).unwrap();
                    let (r, g, b) = match (state.theme, color) {
                        (Theme::Military, Color::White) => (0.6, 0.65, 0.5),
                        (Theme::Military, Color::Black) => (0.35, 0.38, 0.28),
                        (Theme::Robots, Color::White) => (0.7, 0.75, 0.85),
                        (Theme::Robots, Color::Black) => (0.4, 0.25, 0.55),
                    };
                    let height = match piece {
                        Piece::Pawn => 0.25,
                        Piece::Knight | Piece::Bishop => 0.45,
                        Piece::Rook => 0.55,
                        Piece::Queen => 0.7,
                        Piece::King => 0.85,
                    };
                    let (x, y) = square_to_coords(sq);
                    gl::Color3f(r, g, b);
                    gl::PushMatrix();
                    gl::Translatef(x, y, height / 2.0);
                    gl::Scalef(0.3, 0.3, height);
                    // Simple cube
                    draw_cube();
                    gl::PopMatrix();
                }
            }
        }
    }
}

unsafe fn draw_cube() {
    gl::Begin(gl::QUADS);
    // Front
    gl::Vertex3f(-0.5, -0.5, 0.5);
    gl::Vertex3f(0.5, -0.5, 0.5);
    gl::Vertex3f(0.5, 0.5, 0.5);
    gl::Vertex3f(-0.5, 0.5, 0.5);
    // Back
    gl::Vertex3f(-0.5, -0.5, -0.5);
    gl::Vertex3f(-0.5, 0.5, -0.5);
    gl::Vertex3f(0.5, 0.5, -0.5);
    gl::Vertex3f(0.5, -0.5, -0.5);
    // Top
    gl::Vertex3f(-0.5, 0.5, -0.5);
    gl::Vertex3f(-0.5, 0.5, 0.5);
    gl::Vertex3f(0.5, 0.5, 0.5);
    gl::Vertex3f(0.5, 0.5, -0.5);
    // Bottom
    gl::Vertex3f(-0.5, -0.5, -0.5);
    gl::Vertex3f(0.5, -0.5, -0.5);
    gl::Vertex3f(0.5, -0.5, 0.5);
    gl::Vertex3f(-0.5, -0.5, 0.5);
    // Right
    gl::Vertex3f(0.5, -0.5, -0.5);
    gl::Vertex3f(0.5, 0.5, -0.5);
    gl::Vertex3f(0.5, 0.5, 0.5);
    gl::Vertex3f(0.5, -0.5, 0.5);
    // Left
    gl::Vertex3f(-0.5, -0.5, -0.5);
    gl::Vertex3f(-0.5, -0.5, 0.5);
    gl::Vertex3f(-0.5, 0.5, 0.5);
    gl::Vertex3f(-0.5, 0.5, -0.5);
    gl::End();
}

fn main() {
    let app = app::App::default();
    let mut wind = Window::new(100, 100, WIDTH, HEIGHT, "Grok War Chess 3D");
    let mut gl_wind = GlWindow::new(10, 50, WIDTH - 20, HEIGHT - 60, "");
    gl_wind.set_mode(Mode::Opengl3);

    let mut theme_btn = Button::new(10, 10, 160, 30, "Theme: Military");
    theme_btn.set_label_size(12);

    let state = Rc::new(RefCell::new(GameState {
        board: Board::default(),
        theme: Theme::Military,
        selected: None,
        legal_moves: Vec::new(),
    }));

    let state_draw = state.clone();
    gl_wind.draw(move |_| {
        draw_board_and_pieces(&state_draw.borrow());
    });

    let state_click = state.clone();
    gl_wind.handle(move |w, ev| {
        if ev == Event::Push {
            // Basic click-to-square mapping (simplified)
            let (mx, my) = app::event_coords();
            // TODO: proper raycast / inverse projection for square selection
            println!("Click at {}, {} (square picking coming next)", mx, my);
            w.redraw();
            true
        } else {
            false
        }
    });

    let state_theme = state.clone();
    theme_btn.set_callback(move |b| {
        let mut s = state_theme.borrow_mut();
        s.theme = if s.theme == Theme::Military {
            Theme::Robots
        } else {
            Theme::Military
        };
        b.set_label(if s.theme == Theme::Military {
            "Theme: Military"
        } else {
            "Theme: Robots"
        });
    });

    wind.end();
    wind.show();
    gl_wind.show();

    app.run().unwrap();
}
