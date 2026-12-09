# rust-grok-warchess

3D War Chess game in Rust + FLTK (OpenGL) that teaches correct moves as taught by a grandmaster.

## Themes

- **Military**: Tanks, aircraft, artillery (cubes stand in for now; 3D models + attack animations planned)
- **Robots**: Transformers / Robotech-style mechs

## Current Features

- Full chess rules via the `chess` crate
- Basic 3D board rendering with OpenGL (fixed-function)
- Theme switcher (Military / Robots color palettes)
- Piece height by type, color by side + theme
- Selected square and legal-move highlights (selection logic stubbed)

## Next

- Accurate mouse-to-square picking
- Move execution + capture animations
- Grandmaster tip panel
- Real 3D models / procedural pieces

```bash
cargo run
```
