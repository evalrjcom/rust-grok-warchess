use chess::{Board, BoardStatus, ChessMove, Color as ChessColor, MoveGen, Piece, Square};
use fltk::{
    app, button::Button, dialog, enums::*, frame::Frame, input::Input, prelude::*, window::{GlWindow, Window},
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

#[macro_use]
extern crate gl;

const WIDTH: i32 = 1380;
const HEIGHT: i32 = 940;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Theme {
    Military,
    Robots,
}

struct AttackAnim {
    from: Square,
    to: Square,
    start: Instant,
    is_capture: bool,
}

struct GameState {
    board: Board,
    theme: Theme,
    selected: Option<Square>,
    legal_moves: Vec<Square>,
    attack: Option<AttackAnim>,
    status_text: String,
    tip_text: String,
    teaching_moves: Vec<String>,
    teaching_index: usize,
}

const STRATEGIES: &[(&str, &str, &str)] = &[
    ("Italian Game", "e2e4 e7e5 g1f3 b8c6 f1c4", "GM tip: Rapid development + Bc4 targets f7. Castle early and use the open center."),
    ("Sicilian Defense", "e2e4 c7c5", "GM tip: Asymmetric. Black accepts a half-open c-file for queenside counterplay against White's center."),
    ("Queen's Gambit", "d2d4 d7d5 c2c4", "GM tip: Fight for the center. The gambit pawn creates tension; accept or decline based on your style."),
    ("King's Indian", "d2d4 g8f6 c2c4 g7g6", "GM tip: Hypermodern. Let White build a center, then undermine with ...e5 or ...c5."),
    ("French Defense", "e2e4 e7e6", "GM tip: Solid pawn chain. Challenge d4 later with ...c5. Watch the light-squared bishop."),
    ("Ruy Lopez", "e2e4 e7e5 g1f3 b8c6 f1b5", "GM tip: Long-term pressure on the e5 pawn and queenside. Prepare d4 at the right moment."),
    ("Caro-Kann", "e2e4 c7c6", "GM tip: Reliable and solid. Prepares ...d5 without exposing the king or weakening light squares."),
];

const TRAPS: &[(&str, &str, &str)] = &[
    ("Scholar's Mate", "e2e4 e7e5 d1h5 b8c6 f1c4 g8f6 h5f7", "GM tip: The classic f7 assault. Never ignore the queen+bishop battery on f7. Develop with tempo or cover the weak square."),
    ("Fried Liver", "e2e4 e7e5 g1f3 b8c6 f1c4 g8f6 f3g5 d7d5 e4d5 f6d5 g5f7", "GM tip: Nxf7 sac pulls the king into the open. Prefer ...d5 then ...Na5 or ...Nxd5 carefully; don't greedily recapture."),
    ("Legal's Mate", "e2e4 e7e5 g1f3 d7d6 f1c4 c8g4 b1c3 g7g6 f3e5 g4d1 c4f7 e8e7 c3d5", "GM tip: A relative pin is not absolute. The knight can jump when the queen is unprotected. Always calculate the pin fully."),
    ("Blackburne Shilling", "e2e4 e7e5 g1f3 b8c6 f1c4 c6d4 f3e5 d8g5 e5f7 g5g2 h1f1 g2e4 f1e1 d4f3", "GM tip: Greedy Nxe5 loses. Black's Qg5 and Nd4 create a smothered mate net. Decline the pawn and develop."),
    ("Elephant Trap", "d2d4 d7d5 c2c4 e7e6 b1c3 g8f6 c1g5 f8b4 e2e3 d8a5 g5f6 b4c3 f6e7 c3b2 e7d8 b2a1", "GM tip: In the QGD, ...Bb4+ and ...Qa5 can trap the bishop if White is careless with the pin."),
    ("Lasker Trap", "d2d4 d7d5 c2c4 e7e5 d4e5 d5c4 b1c3 f8b4 e2e3 b8c6 a2a3 b4c3 b2c3 c6e5", "GM tip: Albin Counter-Gambit trap. White's natural development loses a piece to the queen check and knight fork."),
    ("Damiano Trap", "e2e4 e7e5 g1f3 f7f6 f3e5 d8e7 e5f7 e7e4 f7d6 e4e2 d6c8 e2d1 c8e7 d1e1", "GM tip: 2...f6 is a common beginner error. It weakens the king and allows a knight fork that wins material."),
    ("Stafford Gambit", "e2e4 e7e5 g1f3 g8f6 f3e5 f6c6 e5c6 d7c6", "GM tip: Black sacs a pawn for rapid development and open lines. White must return material carefully or face a fierce attack."),
];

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

fn screen_to_board(mx: i32, my: i32, win_w: i32, win_h: i32) -> Option<Square> {
    let nx = (mx as f32 / win_w as f32) * 10.0 - 5.0;
    let ny = ((win_h - my) as f32 / win_h as f32) * 8.0 - 4.0;
    let x = nx * 0.85 - ny * 0.25;
    let y = ny * 0.9 + nx * 0.15;
    coords_to_square(x, y)
}

fn piece_color(theme: Theme, color: ChessColor) -> (f32, f32, f32) {
    match (theme, color) {
        (Theme::Military, ChessColor::White) => (0.55, 0.62, 0.42),
        (Theme::Military, ChessColor::Black) => (0.32, 0.35, 0.25),
        (Theme::Robots, ChessColor::White) => (0.72, 0.78, 0.88),
        (Theme::Robots, ChessColor::Black) => (0.38, 0.22, 0.52),
    }
}

unsafe fn draw_cube(sx: f32, sy: f32, sz: f32) {
    gl::PushMatrix();
    gl::Scalef(sx, sy, sz);
    gl::Begin(gl::QUADS);
    gl::Vertex3f(-0.5, -0.5, 0.5); gl::Vertex3f(0.5, -0.5, 0.5); gl::Vertex3f(0.5, 0.5, 0.5); gl::Vertex3f(-0.5, 0.5, 0.5);
    gl::Vertex3f(-0.5, -0.5, -0.5); gl::Vertex3f(-0.5, 0.5, -0.5); gl::Vertex3f(0.5, 0.5, -0.5); gl::Vertex3f(0.5, -0.5, -0.5);
    gl::Vertex3f(-0.5, 0.5, -0.5); gl::Vertex3f(-0.5, 0.5, 0.5); gl::Vertex3f(0.5, 0.5, 0.5); gl::Vertex3f(0.5, 0.5, -0.5);
    gl::Vertex3f(-0.5, -0.5, -0.5); gl::Vertex3f(0.5, -0.5, -0.5); gl::Vertex3f(0.5, -0.5, 0.5); gl::Vertex3f(-0.5, -0.5, 0.5);
    gl::Vertex3f(0.5, -0.5, -0.5); gl::Vertex3f(0.5, 0.5, -0.5); gl::Vertex3f(0.5, 0.5, 0.5); gl::Vertex3f(0.5, -0.5, 0.5);
    gl::Vertex3f(-0.5, -0.5, -0.5); gl::Vertex3f(-0.5, -0.5, 0.5); gl::Vertex3f(-0.5, 0.5, 0.5); gl::Vertex3f(-0.5, 0.5, -0.5);
    gl::End();
    gl::PopMatrix();
}

unsafe fn draw_piece(piece: Piece, theme: Theme, color: ChessColor) {
    let (r, g, b) = piece_color(theme, color);
    gl::Color3f(r, g, b);
    match theme {
        Theme::Military => {
            gl::PushMatrix(); gl::Translatef(0.0, 0.0, 0.12); draw_cube(0.55, 0.7, 0.22); gl::PopMatrix();
            gl::PushMatrix(); gl::Translatef(-0.28, 0.0, 0.08); draw_cube(0.12, 0.75, 0.16); gl::PopMatrix();
            gl::PushMatrix(); gl::Translatef(0.28, 0.0, 0.08); draw_cube(0.12, 0.75, 0.16); gl::PopMatrix();
            let turret_h = match piece {
                Piece::Pawn => 0.18, Piece::Knight | Piece::Bishop => 0.28,
                Piece::Rook => 0.32, Piece::Queen => 0.38, Piece::King => 0.45,
            };
            gl::PushMatrix(); gl::Translatef(0.0, 0.0, 0.22 + turret_h * 0.5); draw_cube(0.38, 0.38, turret_h); gl::PopMatrix();
            if piece != Piece::Pawn {
                gl::PushMatrix(); gl::Translatef(0.0, 0.35, 0.28); gl::Rotatef(90.0, 1.0, 0.0, 0.0); draw_cube(0.08, 0.08, 0.45); gl::PopMatrix();
            }
        }
        Theme::Robots => {
            let body_h = match piece {
                Piece::Pawn => 0.35, Piece::Knight | Piece::Bishop => 0.5,
                Piece::Rook => 0.55, Piece::Queen => 0.65, Piece::King => 0.75,
            };
            gl::PushMatrix(); gl::Translatef(0.0, 0.0, body_h * 0.4); draw_cube(0.32, 0.28, body_h * 0.7); gl::PopMatrix();
            gl::PushMatrix(); gl::Translatef(0.0, 0.0, body_h * 0.85); draw_cube(0.22, 0.22, 0.22); gl::PopMatrix();
            gl::PushMatrix(); gl::Translatef(-0.28, 0.0, body_h * 0.45); draw_cube(0.1, 0.12, body_h * 0.5); gl::PopMatrix();
            gl::PushMatrix(); gl::Translatef(0.28, 0.0, body_h * 0.45); draw_cube(0.1, 0.12, body_h * 0.5); gl::PopMatrix();
            gl::PushMatrix(); gl::Translatef(-0.12, 0.0, 0.1); draw_cube(0.1, 0.12, 0.22); gl::PopMatrix();
            gl::PushMatrix(); gl::Translatef(0.12, 0.0, 0.1); draw_cube(0.1, 0.12, 0.22); gl::PopMatrix();
        }
    }
}

unsafe fn draw_attack_beam(from: Square, to: Square, progress: f32, theme: Theme, is_capture: bool) {
    let (x1, y1) = square_to_coords(from);
    let (x2, y2) = square_to_coords(to);
    let z = 0.35;
    let px = x1 + (x2 - x1) * progress;
    let py = y1 + (y2 - y1) * progress;
    gl::LineWidth(4.0);
    if theme == Theme::Military { gl::Color3f(1.0, 0.6, 0.1); } else { gl::Color3f(0.3, 0.8, 1.0); }
    gl::Begin(gl::LINES);
    gl::Vertex3f(x1, y1, z); gl::Vertex3f(px, py, z);
    gl::End();
    gl::PushMatrix();
    gl::Translatef(px, py, z);
    if theme == Theme::Military { gl::Color3f(1.0, 0.4, 0.0); draw_cube(0.12, 0.12, 0.18); }
    else { gl::Color3f(0.4, 0.9, 1.0); draw_cube(0.14, 0.14, 0.14); }
    gl::PopMatrix();
    if is_capture && progress > 0.85 {
        let scale = (progress - 0.85) * 8.0;
        gl::PushMatrix();
        gl::Translatef(x2, y2, 0.2);
        gl::Color4f(1.0, 0.5, 0.1, 0.7);
        draw_cube(0.4 * scale, 0.4 * scale, 0.2 * scale);
        gl::PopMatrix();
    }
}

fn update_status(state: &mut GameState) {
    let turn = if state.board.side_to_move() == ChessColor::White { "White" } else { "Black" };
    state.status_text = match state.board.status() {
        BoardStatus::Ongoing => format!("{} to move", turn),
        BoardStatus::Checkmate => format!("Checkmate — {} wins", if state.board.side_to_move() == ChessColor::White { "Black" } else { "White" }),
        BoardStatus::Stalemate => "Stalemate".to_string(),
    };
}

fn draw_board_and_pieces(state: &GameState) {
    let anim_progress = state.attack.as_ref().map(|a| (a.start.elapsed().as_secs_f32() / 0.6).min(1.0));
    unsafe {
        gl::ClearColor(0.08, 0.08, 0.12, 1.0);
        gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        gl::Enable(gl::DEPTH_TEST);
        gl::Enable(gl::BLEND);
        gl::BlendFunc(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
        gl::MatrixMode(gl::PROJECTION); gl::LoadIdentity();
        gl::Ortho(-5.0, 5.0, -4.0, 4.0, -10.0, 10.0);
        gl::MatrixMode(gl::MODELVIEW); gl::LoadIdentity();
        gl::Rotatef(25.0, 1.0, 0.0, 0.0); gl::Rotatef(-30.0, 0.0, 1.0, 0.0);

        for rank in 0..8 {
            for file in 0..8 {
                let dark = (rank + file) % 2 == 0;
                gl::Color3f(if dark { 0.25 } else { 0.75 }, if dark { 0.22 } else { 0.70 }, if dark { 0.18 } else { 0.62 });
                let x = file as f32 - 3.5; let y = rank as f32 - 3.5;
                gl::Begin(gl::QUADS);
                gl::Vertex3f(x - 0.48, y - 0.48, 0.0); gl::Vertex3f(x + 0.48, y - 0.48, 0.0);
                gl::Vertex3f(x + 0.48, y + 0.48, 0.0); gl::Vertex3f(x - 0.48, y + 0.48, 0.0);
                gl::End();
            }
        }

        if let Some(sel) = state.selected {
            let (x, y) = square_to_coords(sel);
            gl::Color4f(0.2, 0.8, 0.3, 0.55);
            gl::Begin(gl::QUADS);
            gl::Vertex3f(x - 0.46, y - 0.46, 0.01); gl::Vertex3f(x + 0.46, y - 0.46, 0.01);
            gl::Vertex3f(x + 0.46, y + 0.46, 0.01); gl::Vertex3f(x - 0.46, y + 0.46, 0.01);
            gl::End();
        }
        for &mv in &state.legal_moves {
            let (x, y) = square_to_coords(mv);
            gl::Color4f(0.3, 0.6, 1.0, 0.45);
            gl::Begin(gl::QUADS);
            gl::Vertex3f(x - 0.32, y - 0.32, 0.015); gl::Vertex3f(x + 0.32, y - 0.32, 0.015);
            gl::Vertex3f(x + 0.32, y + 0.32, 0.015); gl::Vertex3f(x - 0.32, y + 0.32, 0.015);
            gl::End();
        }

        if let (Some(anim), Some(p)) = (&state.attack, anim_progress) {
            if p < 1.0 { draw_attack_beam(anim.from, anim.to, p, state.theme, anim.is_capture); }
        }

        for rank in 0..8 {
            for file in 0..8 {
                let sq = Square::make_square(chess::Rank::from_index(rank), chess::File::from_index(file));
                if let Some(piece) = state.board.piece_on(sq) {
                    let color = state.board.color_on(sq).unwrap_or(ChessColor::White);
                    let (x, y) = square_to_coords(sq);
                    gl::PushMatrix(); gl::Translatef(x, y, 0.0);
                    draw_piece(piece, state.theme, color);
                    gl::PopMatrix();
                }
            }
        }
    }
}

fn apply_one_move(board: &mut Board, uci: &str) -> Option<ChessMove> {
    if let Ok(mv) = uci.parse::<ChessMove>() {
        if board.legal(mv) {
            *board = board.make_move_new(mv);
            return Some(mv);
        }
    }
    None
}

fn load_uci_moves(text: &str) -> Vec<String> {
    text.split_whitespace()
        .filter(|s| s.len() >= 4 && s.chars().all(|c| c.is_alphanumeric()))
        .map(|s| s.to_string())
        .collect()
}

fn main() {
    let app = app::App::default();
    let mut wind = Window::new(10, 5, WIDTH, HEIGHT, "Grok War Chess 3D");

    let mut status = Frame::new(160, 2, 520, 18, "White to move");
    status.set_label_size(12); status.set_label_color(Color::White);

    let mut tip = Frame::new(160, 20, 1100, 16, "Strategies | Traps (GM tips) | Load Moves. Next Move to step.");
    tip.set_label_size(11); tip.set_label_color(Color::Yellow);

    let mut theme_btn = Button::new(6, 1, 140, 18, "Theme: Military");
    theme_btn.set_label_size(10);

    let mut next_btn = Button::new(6, 20, 85, 18, "Next Move");
    next_btn.set_label_size(10);

    let mut reset_btn = Button::new(95, 20, 65, 18, "Reset");
    reset_btn.set_label_size(10);

    let mut load_btn = Button::new(164, 20, 95, 18, "Load Moves");
    load_btn.set_label_size(10);

    let mut strat_btns = Vec::new();
    for (i, (name, _, _)) in STRATEGIES.iter().enumerate() {
        let mut b = Button::new(6 + (i as i32) * 115, 42, 110, 16, *name);
        b.set_label_size(8);
        strat_btns.push(b);
    }

    let mut trap_btns = Vec::new();
    for (i, (name, _, _)) in TRAPS.iter().enumerate() {
        let row = i / 4;
        let col = i % 4;
        let mut b = Button::new(6 + (col as i32) * 170, 62 + (row as i32) * 18, 162, 16, *name);
        b.set_label_size(8);
        trap_btns.push(b);
    }

    let mut gl_wind = GlWindow::new(6, 100, WIDTH - 12, HEIGHT - 106, "");
    gl_wind.set_mode(Mode::Opengl3);

    let state = Rc::new(RefCell::new(GameState {
        board: Board::default(),
        theme: Theme::Military,
        selected: None,
        legal_moves: Vec::new(),
        attack: None,
        status_text: "White to move".into(),
        tip_text: "".into(),
        teaching_moves: Vec::new(),
        teaching_index: 0,
    }));

    let state_draw = state.clone();
    gl_wind.draw(move |_| draw_board_and_pieces(&state_draw.borrow()));

    let state_anim = state.clone();
    let mut gl_anim = gl_wind.clone();
    app::add_timeout3(0.03, move |h| {
        let mut s = state_anim.borrow_mut();
        if let Some(a) = &s.attack {
            if a.start.elapsed() > Duration::from_millis(700) { s.attack = None; }
            gl_anim.redraw();
        }
        app::repeat_timeout3(0.03, h);
    });

    let state_click = state.clone();
    let mut status_c = status.clone();
    gl_wind.handle(move |w, ev| {
        if ev == Event::Push {
            let (mx, my) = app::event_coords();
            if let Some(sq) = screen_to_board(mx, my, w.w(), w.h()) {
                let mut s = state_click.borrow_mut();
                if let Some(sel) = s.selected {
                    if s.legal_moves.contains(&sq) {
                        let mv = ChessMove::new(sel, sq, None);
                        let cap = s.board.piece_on(sq).is_some();
                        s.attack = Some(AttackAnim { from: sel, to: sq, start: Instant::now(), is_capture: cap });
                        s.board = s.board.make_move_new(mv);
                        update_status(&mut s);
                        status_c.set_label(&s.status_text);
                        s.selected = None; s.legal_moves.clear();
                    } else if s.board.piece_on(sq).is_some() && s.board.color_on(sq) == Some(s.board.side_to_move()) {
                        s.selected = Some(sq);
                        s.legal_moves = MoveGen::new_legal(&s.board).filter(|m| m.get_source() == sq).map(|m| m.get_dest()).collect();
                    } else { s.selected = None; s.legal_moves.clear(); }
                } else if s.board.piece_on(sq).is_some() && s.board.color_on(sq) == Some(s.board.side_to_move()) {
                    s.selected = Some(sq);
                    s.legal_moves = MoveGen::new_legal(&s.board).filter(|m| m.get_source() == sq).map(|m| m.get_dest()).collect();
                }
            }
            w.redraw();
            true
        } else { false }
    });

    let state_theme = state.clone();
    let mut gl_theme = gl_wind.clone();
    theme_btn.set_callback(move |b| {
        let mut s = state_theme.borrow_mut();
        s.theme = if s.theme == Theme::Military { Theme::Robots } else { Theme::Military };
        b.set_label(if s.theme == Theme::Military { "Theme: Military" } else { "Theme: Robots" });
        gl_theme.redraw();
    });

    let state_next = state.clone();
    let mut tip_next = tip.clone();
    let mut status_next = status.clone();
    let mut gl_next = gl_wind.clone();
    next_btn.set_callback(move |_| {
        let mut s = state_next.borrow_mut();
        if s.teaching_index < s.teaching_moves.len() {
            let uci = s.teaching_moves[s.teaching_index].clone();
            if let Some(mv) = apply_one_move(&mut s.board, &uci) {
                s.attack = Some(AttackAnim {
                    from: mv.get_source(),
                    to: mv.get_dest(),
                    start: Instant::now(),
                    is_capture: false,
                });
                s.teaching_index += 1;
                update_status(&mut s);
                status_next.set_label(&s.status_text);
                tip_next.set_label(&format!("Step {}/{} — {}", s.teaching_index, s.teaching_moves.len(), s.tip_text));
            }
            gl_next.redraw();
        }
    });

    let state_reset = state.clone();
    let mut tip_reset = tip.clone();
    let mut status_reset = status.clone();
    let mut gl_reset = gl_wind.clone();
    reset_btn.set_callback(move |_| {
        let mut s = state_reset.borrow_mut();
        s.board = Board::default();
        s.teaching_moves.clear();
        s.teaching_index = 0;
        s.selected = None;
        s.legal_moves.clear();
        s.attack = None;
        update_status(&mut s);
        status_reset.set_label(&s.status_text);
        tip_reset.set_label("Board reset. Choose a strategy or trap.");
        gl_reset.redraw();
    });

    let state_load = state.clone();
    let mut tip_load = tip.clone();
    let mut status_load = status.clone();
    let mut gl_load = gl_wind.clone();
    load_btn.set_callback(move |_| {
        let mut input = Input::new(200, 200, 420, 28, "Paste UCI moves:");
        input.set_value("e2e4 e7e5 g1f3 b8c6");
        let mut ok = Button::new(340, 240, 70, 24, "Load");
        let mut win = Window::new(280, 170, 500, 90, "Load Moves");
        win.add(&input);
        win.add(&ok);
        win.end();
        win.show();

        let state_l = state_load.clone();
        let mut tip_l = tip_load.clone();
        let mut status_l = status_load.clone();
        let mut gl_l = gl_load.clone();
        ok.set_callback(move |_| {
            let text = input.value();
            let moves = load_uci_moves(&text);
            let mut s = state_l.borrow_mut();
            s.board = Board::default();
            s.teaching_moves = moves;
            s.teaching_index = 0;
            s.selected = None;
            s.legal_moves.clear();
            s.attack = None;
            s.tip_text = "Custom line loaded".into();
            update_status(&mut s);
            status_l.set_label(&s.status_text);
            tip_l.set_label(&format!("Loaded {} moves. Press Next Move.", s.teaching_moves.len()));
            gl_l.redraw();
        });
    });

    for (i, btn) in strat_btns.iter_mut().enumerate() {
        let state_s = state.clone();
        let mut tip_s = tip.clone();
        let mut status_s = status.clone();
        let mut gl_s = gl_wind.clone();
        let moves_str = STRATEGIES[i].1.to_string();
        let tip = STRATEGIES[i].2.to_string();
        let name = STRATEGIES[i].0.to_string();
        btn.set_callback(move |_| {
            let mut s = state_s.borrow_mut();
            s.board = Board::default();
            s.teaching_moves = load_uci_moves(&moves_str);
            s.teaching_index = 0;
            s.selected = None;
            s.legal_moves.clear();
            s.attack = None;
            s.tip_text = tip.clone();
            update_status(&mut s);
            status_s.set_label(&s.status_text);
            tip_s.set_label(&format!("{} — {}", name, tip));
            gl_s.redraw();
        });
    }

    for (i, btn) in trap_btns.iter_mut().enumerate() {
        let state_s = state.clone();
        let mut tip_s = tip.clone();
        let mut status_s = status.clone();
        let mut gl_s = gl_wind.clone();
        let moves_str = TRAPS[i].1.to_string();
        let tip = TRAPS[i].2.to_string();
        let name = TRAPS[i].0.to_string();
        btn.set_callback(move |_| {
            let mut s = state_s.borrow_mut();
            s.board = Board::default();
            s.teaching_moves = load_uci_moves(&moves_str);
            s.teaching_index = 0;
            s.selected = None;
            s.legal_moves.clear();
            s.attack = None;
            s.tip_text = tip.clone();
            update_status(&mut s);
            status_s.set_label(&s.status_text);
            tip_s.set_label(&format!("TRAP: {} — {}", name, tip));
            gl_s.redraw();
        });
    }

    wind.end();
    wind.show();
    gl_wind.show();
    app.run().unwrap();
}
