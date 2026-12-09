# rust-grok-warchess

3D War Chess trainer in Rust + FLTK.

## Features
- Procedural tanks (Military) and mechs (Robots)
- Theme-aware attack animations (missile / energy beam)
- Legal moves only + status (turn/checkmate/stalemate)
- **Strategy teaching mode**: load classic openings and step through them with **Next Move**
  - Italian Game, Sicilian, Queen's Gambit, King's Indian, French, Ruy Lopez, Caro-Kann
  - Each shows a one-line grandmaster idea

## Controls
- Strategy buttons → load opening
- **Next Move** → play the next move in the teaching line (with animation)
- **Reset** → start position
- Click pieces normally to play free games

## Free data for more strategies
Lichess open database (CC0): https://database.lichess.org

```bash
cargo run --release
```
