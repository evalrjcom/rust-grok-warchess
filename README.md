# rust-grok-warchess

3D War Chess in Rust + FLTK that teaches correct moves and classic strategies.

## Themes (procedural models)
- **Military**: Tanks with tracks, hull, turret, barrel
- **Robots**: Mechs with torso, head, arms, legs

## Attack Animations
On capture (or any move): theme-aware projectile
- Military: orange missile trail + explosion burst
- Robots: blue energy beam + burst

## Strategy Teaching
Five classic openings embedded with one-line grandmaster-style tips:
- Italian Game
- Sicilian Defense
- Queen's Gambit
- King's Indian
- French Defense

Click a strategy button to load the opening position and read the idea.

## Free Chess Databases (for future expansion)
- **Lichess open database** (CC0): https://database.lichess.org — every rated game, perfect for training data
- TWIC (The Week in Chess): weekly high-quality OTB games
- LumbrasGigaBase: cleaned master games (CC BY-NC for personal use)

## Build
```bash
cargo run --release
```

See Releases for single-file Windows/Linux binaries.
