# rust-grok-warchess

3D War Chess game in Rust + FLTK (OpenGL) that teaches correct moves as taught by a grandmaster.

## Themes

- **Military**: Tanks, aircraft, artillery
- **Robots**: Transformers / Robotech-style mechs

## Releases (single binaries)

Download from the [Releases](https://github.com/evalrjcom/rust-grok-warchess/releases) page:

- `rust-grok-warchess-linux-x86_64` — single executable (FLTK statically linked; needs libX11/libGL which are standard on desktop Linux)
- `rust-grok-warchess-windows-x86_64.exe` — standalone Windows executable

Built with size-optimized release profile (`opt-level=z`, LTO, strip, panic=abort).

## Build from source

```bash
cargo build --release
```

## Current Features

- Full chess rules via the `chess` crate
- Basic 3D board rendering with OpenGL
- Theme switcher (Military / Robots)
- Piece height by type, color by side + theme

## Next

- Accurate mouse-to-square picking
- Move execution + capture animations
- Grandmaster tip panel
- Real 3D models / procedural pieces
