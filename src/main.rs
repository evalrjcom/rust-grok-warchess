use chess::{Board, BoardStatus, ChessMove, Color as ChessColor, MoveGen, Piece, Square};
use fltk::{
    app, button::Button, draw, enums::*, frame::Frame, input::Input, prelude::*, window::Window,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

const WIDTH: i32 = 1380;
const HEIGHT: i32 = 940;

/// Piece-set themes. Full 3D models (tanks / mechs) planned for a later OpenGL pass.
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
    suggested: Option<(Square, Square)>,
    suggestion_text: String,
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
    ("Fishing Pole", "e2e4 e7e5 g1f3 b8c6 f1b5 g8f6 e1g1 g7g5", "GM tip: Black's ...g5 and ...Rg8 plan a kingside pawn storm after castling. White must not grab the g-pawn carelessly; close the position or counter in the center."),
    ("Noah's Ark", "e2e4 e7e5 g1f3 b8c6 f1b5 a7a6 b5a4 b7b5 a4b3 c6a5", "GM tip: The classic Ruy Lopez trap of the light-squared bishop. ...Na5 followed by ...c5 and ...c4 can bury Bb3. Retreat or exchange early."),
    ("Traxler Counter", "e2e4 e7e5 g1f3 b8c6 f1c4 g8f6 f3g5 f8c5", "GM tip: Instead of the Fried Liver, Black ignores the knight and counter-attacks f2. Extremely sharp; calculate every check."),
    ("Cambridge Springs", "d2d4 d7d5 c2c4 e7e6 b1c3 g8f6 c1g5 b8d7 e2e3 c7c6 g1f3 d8a5", "GM tip: ...Qa5 pins the knight and pressures the pinned bishop. White must be careful with the b2 and c3 points."),
    ("Budapest Trap", "d2d4 g8f6 c2c4 e7e5 d4e5 f6g4", "GM tip: Early ...Ng4 regains the pawn and creates tactical chances against f2/e3. White should not cling to the extra pawn at the cost of development."),
    ("Englund Gambit", "d2d4 e7e5 d4e5 b8c6 g1f3 d8e7", "GM tip: Black's early queen check aims at the king and development lag. White can return the pawn for a solid center; do not chase the queen blindly."),
];

fn square_to_pixel(sq: Square, origin_x: i32, origin_y: i32, sq_size: i32) -> (i32, i32) {
    let file = sq.get_file().to_index() as i32;
    let rank = 7 - sq.get_rank().to_index() as i32;
    (origin_x + file * sq_size, origin_y + rank * sq_size)
}

fn pixel_to_square(mx: i32, my: i32, origin_x: i32, origin_y: i32, sq_size: i32) -> Option<Square> {
    let file = (mx - origin_x) / sq_size;
    let rank = 7 - (my - origin_y) / sq_size;
    if (0..8).contains(&file) && (0..8).contains(&rank) {
        Some(Square::make_square(
            chess::Rank::from_index(rank as usize),
            chess::File::from_index(file as usize),
        ))
    } else {
        None
    }
}

fn piece_symbol(piece: Piece, color: ChessColor) -> &'static str {
    match (piece, color) {
        (Piece::King, ChessColor::White) => "K",
        (Piece::Queen, ChessColor::White) => "Q",
        (Piece::Rook, ChessColor::White) => "R",
        (Piece::Bishop, ChessColor::White) => "B",
        (Piece::Knight, ChessColor::White) => "N",
        (Piece::Pawn, ChessColor::White) => "P",
        (Piece::King, ChessColor::Black) => "k",
        (Piece::Queen, ChessColor::Black) => "q",
        (Piece::Rook, ChessColor::Black) => "r",
        (Piece::Bishop, ChessColor::Black) => "b",
        (Piece::Knight, ChessColor::Black) => "n",
        (Piece::Pawn, ChessColor::Black) => "p",
    }
}

fn piece_value(piece: Piece) -> i32 {
    match piece {
        Piece::Pawn => 100,
        Piece::Knight => 320,
        Piece::Bishop => 330,
        Piece::Rook => 500,
        Piece::Queen => 900,
        Piece::King => 20000,
    }
}

fn is_center(sq: Square) -> bool {
    matches!(sq, Square::D4 | Square::E4 | Square::D5 | Square::E5)
}

fn score_move(board: &Board, mv: ChessMove) -> (i32, String) {
    let mut score = 0;
    let mut reasons = Vec::new();

    let from = mv.get_source();
    let to = mv.get_dest();
    let piece = board.piece_on(from).unwrap_or(Piece::Pawn);

    if let Some(captured) = board.piece_on(to) {
        let val = piece_value(captured);
        score += val;
        reasons.push(format!(
            "captures {}",
            piece_symbol(captured, board.color_on(to).unwrap_or(ChessColor::Black))
        ));
    }

    if is_center(to) {
        score += 40;
        reasons.push("controls center".into());
    }

    let rank = from.get_rank().to_index();
    let is_white = board.side_to_move() == ChessColor::White;
    if (is_white && rank == 0 && piece != Piece::King) || (!is_white && rank == 7 && piece != Piece::King) {
        score += 25;
        reasons.push("develops piece".into());
    }

    if piece == Piece::King && (from.get_file().to_index() as i32 - to.get_file().to_index() as i32).abs() == 2 {
        score += 80;
        reasons.push("castles for king safety".into());
    }

    if to == Square::F7 || to == Square::F2 {
        score += 35;
        reasons.push("targets weak f-pawn".into());
    }

    if piece == Piece::Pawn && ((is_white && to.get_rank().to_index() >= 3) || (!is_white && to.get_rank().to_index() <= 4)) {
        score += 15;
        reasons.push("advances pawn".into());
    }

    let reason = if reasons.is_empty() {
        "improves position".to_string()
    } else {
        reasons.join(", ")
    };

    (score, reason)
}

fn find_best_move(board: &Board) -> Option<(ChessMove, String)> {
    let mut best: Option<(ChessMove, i32, String)> = None;
    for mv in MoveGen::new_legal(board) {
        let (score, reason) = score_move(board, mv);
        if best.as_ref().map_or(true, |(_, s, _)| score > *s) {
            best = Some((mv, score, reason));
        }
    }
    best.map(|(mv, _, r)| (mv, r))
}

fn update_status(state: &mut GameState) {
    let turn = if state.board.side_to_move() == ChessColor::White {
        "White"
    } else {
        "Black"
    };
    state.status_text = match state.board.status() {
        BoardStatus::Ongoing => format!("{} to move", turn),
        BoardStatus::Checkmate => format!(
            "Checkmate \u2014 {} wins",
            if state.board.side_to_move() == ChessColor::White {
                "Black"
            } else {
                "White"
            }
        ),
        BoardStatus::Stalemate => "Stalemate".to_string(),
    };
}

fn draw_attack_visual(
    state: &GameState,
    origin_x: i32,
    origin_y: i32,
    sq_size: i32,
) {
    let Some(anim) = &state.attack else { return };
    let elapsed = anim.start.elapsed().as_millis() as f32;
    let duration = 900.0;
    let t = (elapsed / duration).clamp(0.0, 1.0);

    let (x1, y1) = square_to_pixel(anim.from, origin_x, origin_y, sq_size);
    let (x2, y2) = square_to_pixel(anim.to, origin_x, origin_y, sq_size);
    let cx1 = x1 + sq_size / 2;
    let cy1 = y1 + sq_size / 2;
    let cx2 = x2 + sq_size / 2;
    let cy2 = y2 + sq_size / 2;

    let px = cx1 as f32 + (cx2 - cx1) as f32 * t;
    let py = cy1 as f32 + (cy2 - cy1) as f32 * t;

    match state.theme {
        Theme::Military => {
            draw::set_draw_color(Color::from_rgb(255, 120, 20));
            draw::set_line_style(LineStyle::Solid, 5);
            draw::draw_line(cx1, cy1, px as i32, py as i32);
            draw::set_draw_color(Color::from_rgb(255, 220, 80));
            draw::set_line_style(LineStyle::Solid, 3);
            draw::draw_line(cx1, cy1, px as i32, py as i32);
            draw::draw_rect_fill(px as i32 - 4, py as i32 - 4, 8, 8, Color::from_rgb(255, 60, 20));

            if anim.is_capture && t > 0.75 {
                let flash = ((t - 0.75) / 0.25).min(1.0);
                let r = (18.0 + 30.0 * flash) as i32;
                draw::draw_rect_fill(
                    cx2 - r,
                    cy2 - r,
                    r * 2,
                    r * 2,
                    Color::from_rgb(255, (180.0 * (1.0 - flash)) as u8, 30),
                );
                let r2 = r + 8;
                draw::set_draw_color(Color::from_rgb(255, 100, 40));
                draw::set_line_style(LineStyle::Solid, 2);
                draw::draw_arc(cx2 - r2, cy2 - r2, r2 * 2, r2 * 2, 0, 360);
            }
        }
        Theme::Robots => {
            draw::set_draw_color(Color::from_rgb(40, 220, 255));
            draw::set_line_style(LineStyle::Solid, 6);
            draw::draw_line(cx1, cy1, px as i32, py as i32);
            draw::set_draw_color(Color::from_rgb(200, 255, 255));
            draw::set_line_style(LineStyle::Solid, 2);
            draw::draw_line(cx1, cy1, px as i32, py as i32);
            draw::draw_rect_fill(
                px as i32 - 5,
                py as i32 - 5,
                10,
                10,
                Color::from_rgb(180, 80, 255),
            );

            if anim.is_capture && t > 0.7 {
                let flash = ((t - 0.7) / 0.3).min(1.0);
                let r = (12.0 + 28.0 * flash) as i32;
                draw::draw_rect_fill(
                    cx2 - r,
                    cy2 - r,
                    r * 2,
                    r * 2,
                    Color::from_rgb(
                        (80.0 + 100.0 * flash) as u8,
                        (180.0 * (1.0 - flash * 0.5)) as u8,
                        255,
                    ),
                );
                draw::set_draw_color(Color::from_rgb(255, 100, 255));
                draw::set_line_style(LineStyle::Solid, 2);
                let s = (r as f32 * 1.4) as i32;
                draw::draw_line(cx2 - s, cy2, cx2 + s, cy2);
                draw::draw_line(cx2, cy2 - s, cx2, cy2 + s);
            }
        }
    }
    draw::set_line_style(LineStyle::Solid, 0);
}

fn draw_board_and_pieces(state: &GameState, w: &Window) {
    let ww = w.w();
    let wh = w.h();
    let margin = 20;
    let board_size = (ww.min(wh) - margin * 2).max(200);
    let sq_size = board_size / 8;
    let origin_x = (ww - board_size) / 2;
    let origin_y = (wh - board_size) / 2;

    draw::draw_rect_fill(0, 0, ww, wh, Color::from_rgb(20, 20, 30));

    for rank in 0..8 {
        for file in 0..8 {
            let dark = (rank + file) % 2 == 0;
            let color = if dark {
                Color::from_rgb(64, 56, 46)
            } else {
                Color::from_rgb(191, 178, 158)
            };
            let x = origin_x + file * sq_size;
            let y = origin_y + rank * sq_size;
            draw::draw_rect_fill(x, y, sq_size, sq_size, color);
        }
    }

    if let Some((from, to)) = state.suggested {
        let (x1, y1) = square_to_pixel(from, origin_x, origin_y, sq_size);
        let (x2, y2) = square_to_pixel(to, origin_x, origin_y, sq_size);
        draw::draw_rect_fill(
            x1 + 4,
            y1 + 4,
            sq_size - 8,
            sq_size - 8,
            Color::from_rgb(220, 180, 40),
        );
        draw::draw_rect_fill(
            x2 + 4,
            y2 + 4,
            sq_size - 8,
            sq_size - 8,
            Color::from_rgb(220, 180, 40),
        );
    }

    if let Some(sel) = state.selected {
        let (x, y) = square_to_pixel(sel, origin_x, origin_y, sq_size);
        draw::draw_rect_fill(
            x + 2,
            y + 2,
            sq_size - 4,
            sq_size - 4,
            Color::from_rgb(50, 200, 80),
        );
    }
    for &mv in &state.legal_moves {
        let (x, y) = square_to_pixel(mv, origin_x, origin_y, sq_size);
        draw::draw_rect_fill(
            x + sq_size / 4,
            y + sq_size / 4,
            sq_size / 2,
            sq_size / 2,
            Color::from_rgb(80, 150, 255),
        );
    }

    // Themed geometric pieces (simple shapes + letter \u2014 full 3D models later)
    draw::set_font(Font::HelveticaBold, (sq_size as f32 * 0.38) as i32);
    for rank in 0..8 {
        for file in 0..8 {
            let sq = Square::make_square(
                chess::Rank::from_index(rank),
                chess::File::from_index(file),
            );
            if let Some(piece) = state.board.piece_on(sq) {
                let color = state.board.color_on(sq).unwrap_or(ChessColor::White);
                let (x, y) = square_to_pixel(sq, origin_x, origin_y, sq_size);
                let cx = x + sq_size / 2;
                let cy = y + sq_size / 2;
                let r = sq_size / 3;

                let (body, accent, text_col) = match (state.theme, color) {
                    (Theme::Military, ChessColor::White) => (
                        Color::from_rgb(70, 110, 60),
                        Color::from_rgb(180, 160, 80),
                        Color::White,
                    ),
                    (Theme::Military, ChessColor::Black) => (
                        Color::from_rgb(80, 55, 40),
                        Color::from_rgb(160, 100, 60),
                        Color::from_rgb(240, 230, 210),
                    ),
                    (Theme::Robots, ChessColor::White) => (
                        Color::from_rgb(40, 80, 140),
                        Color::from_rgb(120, 200, 255),
                        Color::White,
                    ),
                    (Theme::Robots, ChessColor::Black) => (
                        Color::from_rgb(90, 30, 110),
                        Color::from_rgb(200, 80, 255),
                        Color::from_rgb(240, 220, 255),
                    ),
                };

                match piece {
                    Piece::Pawn => {
                        draw::draw_rect_fill(cx - r / 2, cy - r / 4, r, r / 2, body);
                        draw::draw_circle_fill(cx, cy - r / 2, r / 3, accent);
                    }
                    Piece::Knight => {
                        draw::draw_rect_fill(cx - r, cy - r / 2, r * 2, r, body);
                        draw::draw_circle_fill(cx + r / 2, cy - r / 3, r / 2, accent);
                    }
                    Piece::Bishop => {
                        draw::draw_rect_fill(cx - r / 2, cy - r, r, r * 2, body);
                        draw::draw_circle_fill(cx, cy - r, r / 3, accent);
                    }
                    Piece::Rook => {
                        draw::draw_rect_fill(cx - r, cy - r / 2, r * 2, r, body);
                        draw::draw_rect_fill(cx - r, cy - r, r * 2, r / 3, accent);
                    }
                    Piece::Queen => {
                        draw::draw_rect_fill(cx - r, cy - r / 2, r * 2, r, body);
                        for i in 0..3 {
                            draw::draw_circle_fill(
                                cx - r / 2 + i * (r / 2),
                                cy - r,
                                r / 4,
                                accent,
                            );
                        }
                    }
                    Piece::King => {
                        draw::draw_rect_fill(cx - r, cy - r / 2, r * 2, r, body);
                        draw::draw_rect_fill(cx - r / 6, cy - r - r / 2, r / 3, r, accent);
                        draw::draw_rect_fill(cx - r / 2, cy - r, r, r / 3, accent);
                    }
                }

                let sym = piece_symbol(piece, color);
                draw::set_draw_color(text_col);
                draw::draw_text2(sym, x, y + sq_size / 6, sq_size, sq_size / 2, Align::Center);
            }
        }
    }

    draw_attack_visual(state, origin_x, origin_y, sq_size);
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
    status.set_label_size(12);
    status.set_label_color(Color::White);

    let mut tip = Frame::new(
        160,
        20,
        1100,
        16,
        "Strategies | Traps | Best Move | Load. Next Move steps the line. Theme changes attack FX.",
    );
    tip.set_label_size(11);
    tip.set_label_color(Color::Yellow);

    let mut theme_btn = Button::new(6, 1, 140, 18, "Theme: Military");
    theme_btn.set_label_size(10);

    let mut next_btn = Button::new(6, 20, 85, 18, "Next Move");
    next_btn.set_label_size(10);

    let mut best_btn = Button::new(95, 20, 90, 18, "Best Move");
    best_btn.set_label_size(10);

    let mut reset_btn = Button::new(190, 20, 65, 18, "Reset");
    reset_btn.set_label_size(10);

    let mut load_btn = Button::new(260, 20, 95, 18, "Load Moves");
    load_btn.set_label_size(10);

    let mut strat_btns = Vec::new();
    for (i, (name, _, _)) in STRATEGIES.iter().enumerate() {
        let mut b = Button::new(6 + (i as i32) * 115, 42, 110, 16, *name);
        b.set_label_size(8);
        strat_btns.push(b);
    }

    let mut trap_btns = Vec::new();
    for (i, (name, _, _)) in TRAPS.iter().enumerate() {
        let row = i / 5;
        let col = i % 5;
        let mut b = Button::new(6 + (col as i32) * 136, 62 + (row as i32) * 18, 130, 16, *name);
        b.set_label_size(8);
        trap_btns.push(b);
    }

    let mut board_win = Window::new(6, 100, WIDTH - 12, HEIGHT - 106, "");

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
        suggested: None,
        suggestion_text: String::new(),
    }));

    let state_draw = state.clone();
    board_win.draw(move |w| draw_board_and_pieces(&state_draw.borrow(), w));

    let state_anim = state.clone();
    let mut board_anim = board_win.clone();
    app::add_timeout3(0.03, move |h| {
        let mut s = state_anim.borrow_mut();
        if let Some(a) = &s.attack {
            if a.start.elapsed() > Duration::from_millis(950) {
                s.attack = None;
            }
            board_anim.redraw();
        }
        app::repeat_timeout3(0.03, h);
    });

    let state_click = state.clone();
    let mut status_c = status.clone();
    board_win.handle(move |w, ev| {
        if ev == Event::Push {
            let (mx, my) = app::event_coords();
            let ww = w.w();
            let wh = w.h();
            let margin = 20;
            let board_size = (ww.min(wh) - margin * 2).max(200);
            let sq_size = board_size / 8;
            let origin_x = (ww - board_size) / 2;
            let origin_y = (wh - board_size) / 2;
            if let Some(sq) = pixel_to_square(mx, my, origin_x, origin_y, sq_size) {
                let mut s = state_click.borrow_mut();
                s.suggested = None;
                if let Some(sel) = s.selected {
                    if s.legal_moves.contains(&sq) {
                        let mv = ChessMove::new(sel, sq, None);
                        let cap = s.board.piece_on(sq).is_some();
                        s.attack = Some(AttackAnim {
                            from: sel,
                            to: sq,
                            start: Instant::now(),
                            is_capture: cap,
                        });
                        s.board = s.board.make_move_new(mv);
                        update_status(&mut s);
                        status_c.set_label(&s.status_text);
                        s.selected = None;
                        s.legal_moves.clear();
                    } else if s.board.piece_on(sq).is_some()
                        && s.board.color_on(sq) == Some(s.board.side_to_move())
                    {
                        s.selected = Some(sq);
                        s.legal_moves = MoveGen::new_legal(&s.board)
                            .filter(|m| m.get_source() == sq)
                            .map(|m| m.get_dest())
                            .collect();
                    } else {
                        s.selected = None;
                        s.legal_moves.clear();
                    }
                } else if s.board.piece_on(sq).is_some()
                    && s.board.color_on(sq) == Some(s.board.side_to_move())
                {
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
    let mut board_theme = board_win.clone();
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
        board_theme.redraw();
    });

    let state_next = state.clone();
    let mut tip_next = tip.clone();
    let mut status_next = status.clone();
    let mut board_next = board_win.clone();
    next_btn.set_callback(move |_| {
        let mut s = state_next.borrow_mut();
        s.suggested = None;
        if s.teaching_index < s.teaching_moves.len() {
            let uci = s.teaching_moves[s.teaching_index].clone();
            if let Some(mv) = apply_one_move(&mut s.board, &uci) {
                s.attack = Some(AttackAnim {
                    from: mv.get_source(),
                    to: mv.get_dest(),
                    start: Instant::now(),
                    is_capture: true,
                });
                s.teaching_index += 1;
                update_status(&mut s);
                status_next.set_label(&s.status_text);
                tip_next.set_label(&format!(
                    "Step {}/{} \u2014 {}",
                    s.teaching_index,
                    s.teaching_moves.len(),
                    s.tip_text
                ));
            }
            board_next.redraw();
        }
    });

    let state_best = state.clone();
    let mut tip_best = tip.clone();
    let mut board_best = board_win.clone();
    best_btn.set_callback(move |_| {
        let mut s = state_best.borrow_mut();
        if let Some((mv, reason)) = find_best_move(&s.board) {
            s.suggested = Some((mv.get_source(), mv.get_dest()));
            s.suggestion_text = format!(
                "Best: {}{} \u2014 {}",
                mv.get_source().to_string(),
                mv.get_dest().to_string(),
                reason
            );
            tip_best.set_label(&s.suggestion_text);
        } else {
            tip_best.set_label("No legal moves.");
        }
        board_best.redraw();
    });

    let state_reset = state.clone();
    let mut tip_reset = tip.clone();
    let mut status_reset = status.clone();
    let mut board_reset = board_win.clone();
    reset_btn.set_callback(move |_| {
        let mut s = state_reset.borrow_mut();
        s.board = Board::default();
        s.teaching_moves.clear();
        s.teaching_index = 0;
        s.selected = None;
        s.legal_moves.clear();
        s.attack = None;
        s.suggested = None;
        update_status(&mut s);
        status_reset.set_label(&s.status_text);
        tip_reset.set_label("Board reset. Choose a strategy, trap, or Best Move.");
        board_reset.redraw();
    });

    let state_load = state.clone();
    let mut tip_load = tip.clone();
    let mut status_load = status.clone();
    let mut board_load = board_win.clone();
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
        let mut board_l = board_load.clone();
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
            s.suggested = None;
            s.tip_text = "Custom line loaded".into();
            update_status(&mut s);
            status_l.set_label(&s.status_text);
            tip_l.set_label(&format!(
                "Loaded {} moves. Press Next Move or Best Move.",
                s.teaching_moves.len()
            ));
            board_l.redraw();
        });
    });

    for (i, btn) in strat_btns.iter_mut().enumerate() {
        let state_s = state.clone();
        let mut tip_s = tip.clone();
        let mut status_s = status.clone();
        let mut board_s = board_win.clone();
        let moves_str = STRATEGIES[i].1.to_string();
        let tip_str = STRATEGIES[i].2.to_string();
        let name = STRATEGIES[i].0.to_string();
        btn.set_callback(move |_| {
            let mut s = state_s.borrow_mut();
            s.board = Board::default();
            s.teaching_moves = load_uci_moves(&moves_str);
            s.teaching_index = 0;
            s.selected = None;
            s.legal_moves.clear();
            s.attack = None;
            s.suggested = None;
            s.tip_text = tip_str.clone();
            update_status(&mut s);
            status_s.set_label(&s.status_text);
            tip_s.set_label(&format!("{} \u2014 {}", name, tip_str));
            board_s.redraw();
        });
    }

    for (i, btn) in trap_btns.iter_mut().enumerate() {
        let state_s = state.clone();
        let mut tip_s = tip.clone();
        let mut status_s = status.clone();
        let mut board_s = board_win.clone();
        let moves_str = TRAPS[i].1.to_string();
        let tip_str = TRAPS[i].2.to_string();
        let name = TRAPS[i].0.to_string();
        btn.set_callback(move |_| {
            let mut s = state_s.borrow_mut();
            s.board = Board::default();
            s.teaching_moves = load_uci_moves(&moves_str);
            s.teaching_index = 0;
            s.selected = None;
            s.legal_moves.clear();
            s.attack = None;
            s.suggested = None;
            s.tip_text = tip_str.clone();
            update_status(&mut s);
            status_s.set_label(&s.status_text);
            tip_s.set_label(&format!("TRAP: {} \u2014 {}", name, tip_str));
            board_s.redraw();
        });
    }

    wind.end();
    wind.show();
    board_win.show();
    app.run().unwrap();
}
