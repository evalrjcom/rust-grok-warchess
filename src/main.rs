use chess::{Board, BoardStatus, ChessMove, Color, MoveGen, Piece, Square};
use fltk::{
    app, button::Button, enums::*, frame::Frame, prelude::*, window::{GlWindow, Window},
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

const WIDTH: i32 = 1280;
const HEIGHT: i32 = 820;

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
    last_capture_time: Option<Instant>,
    status_text: String,
}

fn square_to_coords(sq: Square) -> (f32, f32) {
    let file = sq.get_file().to_index() as f32;
    let rank = sq.get_rank().to_index() as f32;
    (file - 3.5, rank - 3.5)
}

fn coords_to_square(x: f32, y: f32) -> Option<Square> {
    let file = (x + 3.5).round() as i32;
    let rank = (y + 3.5).round() as i32;
    if (0..8).contains(&file) && (0..8).contains(&rank) {
        Some(Square::make_square(
            chess::Rank::from_index(rank as usize),
            chess::File::from_index(file as usize),
        ))
    } else {
        None
    }
}

// Approximate screen-to-board mapping for the current camera
fn screen_to_board(mx: i32, my: i32, win_w: i32, win_h: i32) -> Option<Square> {
    // Normalize mouse to roughly the ortho space used in draw
    let nx = (mx as f32 / win_w as f32) * 10.0 - 5.0;
    let ny = ((win_h - my) as f32 / win_h as f32) * 8.0 - 4.0;
    // Rough inverse of the 25° X / -30° Y rotation (good enough for play)
    let x = nx * 0.85 - ny * 0.25;
    let y = ny * 0.9 + nx * 0.15;
    coords_to_square(x, y)
}

fn piece_color(theme: Theme, color: Color) -> (f32, f32, f32) {
    match (theme, color) {
        (Theme::Military, Color::White) => (0.55, 0.62, 0.42),
        (Theme::Military, Color::Black) => (0.32, 0.35, 0.25),
        (Theme::Robots, Color::White) => (0.72, 0.78, 0.88),
        (Theme::Robots, Color::Black) => (0.38, 0.22, 0.52),
    }
}

unsafe fn draw_cube(sx: f32, sy: f32, sz: f32) {
    gl::PushMatrix();
    gl::Scalef(sx, sy, sz);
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
    gl::PopMatrix();
}

// Simple procedural models — tanks for Military, mechs for Robots
unsafe fn draw_piece(piece: Piece, theme: Theme, color: Color, flash: bool) {
    let (mut r, mut g, mut b) = piece_color(theme, color);
    if flash {
        r = (r + 0.4).min(1.0);
        g = (g + 0.3).min(1.0);
        b = (b + 0.1).min(1.0);
    }
    gl::Color3f(r, g, b);

    match theme {
        Theme::Military => {
            // Tank base
            gl::PushMatrix();
            gl::Translatef(0.0, 0.0, 0.12);
            draw_cube(0.55, 0.7, 0.22);
            gl::PopMatrix();
            // Tracks
            gl::PushMatrix();
            gl::Translatef(-0.28, 0.0, 0.08);
            draw_cube(0.12, 0.75, 0.16);
            gl::PopMatrix();
            gl::PushMatrix();
            gl::Translatef(0.28, 0.0, 0.08);
            draw_cube(0.12, 0.75, 0.16);
            gl::PopMatrix();
            // Turret
            let turret_h = match piece {
                Piece::Pawn => 0.18,
                Piece::Knight | Piece::Bishop => 0.28,
                Piece::Rook => 0.32,
                Piece::Queen => 0.38,
                Piece::King => 0.45,
            };
            gl::PushMatrix();
            gl::Translatef(0.0, 0.0, 0.22 + turret_h * 0.5);
            draw_cube(0.38, 0.38, turret_h);
            gl::PopMatrix();
            // Barrel
            if piece != Piece::Pawn {
                gl::PushMatrix();
                gl::Translatef(0.0, 0.35, 0.28);
                gl::Rotatef(90.0, 1.0, 0.0, 0.0);
                draw_cube(0.08, 0.08, 0.45);
                gl::PopMatrix();
            }
        }
        Theme::Robots => {
            // Mech torso
            let body_h = match piece {
                Piece::Pawn => 0.35,
                Piece::Knight | Piece::Bishop => 0.5,
                Piece::Rook => 0.55,
                Piece::Queen => 0.65,
                Piece::King => 0.75,
            };
            gl::PushMatrix();
            gl::Translatef(0.0, 0.0, body_h * 0.4);
            draw_cube(0.32, 0.28, body_h * 0.7);
            gl::PopMatrix();
            // Head
            gl::PushMatrix();
            gl::Translatef(0.0, 0.0, body_h * 0.85);
            draw_cube(0.22, 0.22, 0.22);
            gl::PopMatrix();
            // Arms
            gl::PushMatrix();
            gl::Translatef(-0.28, 0.0, body_h * 0.45);
            draw_cube(0.1, 0.12, body_h * 0.5);
            gl::PopMatrix();
            gl::PushMatrix();
            gl::Translatef(0.28, 0.0, body_h * 0.45);
            draw_cube(0.1, 0.12, body_h * 0.5);
            gl::PopMatrix();
            // Legs
            gl::PushMatrix();
            gl::Translatef(-0.12, 0.0, 0.1);
            draw_cube(0.1, 0.12, 0.22);
            gl::PopMatrix();
            gl::PushMatrix();
            gl::Translatef(0.12, 0.0, 0.1);
            draw_cube(0.1, 0.12, 0.22);
            gl::PopMatrix();
        }
    }
}

fn update_status(state: &mut GameState) {
    let turn = if state.board.side_to_move() == Color::White {
        "White"
    } else {
        "Black"
    };
    state.status_text = match state.board.status() {
        BoardStatus::Ongoing => format!("{} to move", turn),
        BoardStatus::Checkmate => format!("Checkmate — {} wins", if state.board.side_to_move() == Color::White { "Black" } else { "White" }),
        BoardStatus::Stalemate => "Stalemate".to_string(),
    };
}

fn draw_board_and_pieces(state: &GameState) {
    let flash = state
        .last_capture_time
        .map(|t| t.elapsed() < Duration::from_millis(400))
        .unwrap_or(false);

    unsafe {
        gl::ClearColor(0.08, 0.08, 0.12, 1.0);
        gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        gl::Enable(gl::DEPTH_TEST);
        gl::Enable(gl::BLEND);
        gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);

        gl::MatrixMode(gl::PROJECTION);
        gl::LoadIdentity();
        gl::Ortho(-5.0, 5.0, -4.0, 4.0, -10.0, 10.0);
        gl::MatrixMode(gl::MODELVIEW);
        gl::LoadIdentity();
        gl::Rotatef(25.0, 1.0, 0.0, 0.0);
        gl::Rotatef(-30.0, 0.0, 1.0, 0.0);

        // Board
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

        // Highlights
        if let Some(sel) = state.selected {
            let (x, y) = square_to_coords(sel);
            gl::Color4f(0.2, 0.8, 0.3, 0.55);
            gl::Begin(gl::QUADS);
            gl::Vertex3f(x - 0.46, y - 0.46, 0.01);
            gl::Vertex3f(x + 0.46, y - 0.46, 0.01);
            gl::Vertex3f(x + 0.46, y + 0.46, 0.01);
            gl::Vertex3f(x - 0.46, y + 0.46, 0.01);
            gl::End();
        }
        for &mv in &state.legal_moves {
            let (x, y) = square_to_coords(mv);
            gl::Color4f(0.3, 0.6, 1.0, 0.45);
            gl::Begin(gl::QUADS);
            gl::Vertex3f(x - 0.32, y - 0.32, 0.015);
            gl::Vertex3f(x + 0.32, y - 0.32, 0.015);
            gl::Vertex3f(x + 0.32, y + 0.32, 0.015);
            gl::Vertex3f(x - 0.32, y + 0.32, 0.015);
            gl::End();
        }

        // Pieces
        for rank in 0..8 {
            for file in 0..8 {
                let sq = Square::make_square(
                    chess::Rank::from_index(rank),
                    chess::File::from_index(file),
                );
                if let Some(piece) = state.board.piece_on(sq) {
                    let color = state.board.color_on(sq).unwrap_or(Color::White);
                    let (x, y) = square_to_coords(sq);
                    gl::PushMatrix();
                    gl::Translatef(x, y, 0.0);
                    draw_piece(piece, state.theme, color, flash && state.selected == Some(sq));
                    gl::PopMatrix();
                }
            }
        }
    }
}

fn main() {
    let app = app::App::default();
    let mut wind = Window::new(80, 40, WIDTH, HEIGHT, "Grok War Chess 3D");

    let mut status = Frame::new(180, 8, 700, 28, "White to move");
    status.set_label_size(14);
    status.set_label_color(Color::White);

    let mut theme_btn = Button::new(10, 8, 150, 28, "Theme: Military");
    theme_btn.set_label_size(12);

    let mut gl_wind = GlWindow::new(10, 44, WIDTH - 20, HEIGHT - 54, "");
    gl_wind.set_mode(Mode::Opengl3);

    let state = Rc::new(RefCell::new(GameState {
        board: Board::default(),
        theme: Theme::Military,
        selected: None,
        legal_moves: Vec::new(),
        last_capture_time: None,
        status_text: "White to move".to_string(),
    }));

    let state_draw = state.clone();
    gl_wind.draw(move |_| {
        draw_board_and_pieces(&state_draw.borrow());
    });

    let state_click = state.clone();
    let mut status_click = status.clone();
    gl_wind.handle(move |w, ev| {
        if ev == Event::Push {
            let (mx, my) = app::event_coords();
            if let Some(sq) = screen_to_board(mx, my, w.w(), w.h()) {
                let mut s = state_click.borrow_mut();
                if let Some(sel) = s.selected {
                    if s.legal_moves.contains(&sq) {
                        // Make the move
                        if let Some(mv) = ChessMove::new(sel, sq, None) {
                            let was_capture = s.board.piece_on(sq).is_some();
                            s.board = s.board.make_move_new(mv);
                            if was_capture {
                                s.last_capture_time = Some(Instant::now());
                            }
                            update_status(&mut s);
                            status_click.set_label(&s.status_text);
                        }
                        s.selected = None;
                        s.legal_moves.clear();
                    } else if s.board.piece_on(sq).is_some() && s.board.color_on(sq) == Some(s.board.side_to_move()) {
                        // Reselect
                        s.selected = Some(sq);
                        s.legal_moves = MoveGen::new_legal(&s.board)
                            .filter(|m| m.get_source() == sq)
                            .map(|m| m.get_dest())
                            .collect();
                    } else {
                        s.selected = None;
                        s.legal_moves.clear();
                    }
                } else if s.board.piece_on(sq).is_some() && s.board.color_on(sq) == Some(s.board.side_to_move()) {
                    s.selected = Some(sq);
                    s.legal_moves = MoveGen::new_legal(&s.board)
                        .filter(|m| m.get_source() == sq)
                        .map(|m| m.get_dest())
                        .collect();
                }
            }
            w.redraw();
            true
        } else {
            false
        }
    });

    let state_theme = state.clone();
    let mut gl_for_theme = gl_wind.clone();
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
        gl_for_theme.redraw();
    });

    wind.end();
    wind.show();
    gl_wind.show();

    app.run().unwrap();
}
