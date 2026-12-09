# rust-grok-warchess

3D War Chess in Rust + FLTK that teaches correct moves as taught by a grandmaster.

## Themes (simple procedural models)

- **Military**: Tanks (tracks, hull, turret, barrel) — height and barrel length vary by piece type
- **Robots**: Mechs (torso, head, arms, legs) — size varies by piece type

## Current Features

- Full chess rules via the `chess` crate (legal moves only)
- 3D board with OpenGL
- Theme switcher (Military tanks ↔ Robot mechs)
- Click to select piece → highlights legal destinations → click to move
- Capture flash
- Status label (turn / checkmate / stalemate)
- Size-optimized release profile

## Releases

See [Releases](https://github.com/evalrjcom/rust-grok-warchess/releases) for single-file Windows and Linux binaries.

## Build

```bash
cargo run --release
```

## Next ideas

- Grandmaster tip panel
- Better attack animations (missile / energy beam)
- PGN replay mode
- Adaptive micro-puzzles
