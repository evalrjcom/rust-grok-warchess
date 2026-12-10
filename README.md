# rust-grok-warchess

3D War Chess trainer (currently 2D FLTK) that teaches correct moves with grandmaster principles.

## Features
- **Best Move** — scores legal moves by GM ideas (captures, center, development, castling, f7/f2)
- **Theme switch** — Military vs Robots changes attack FX and piece plates
- **Attack visuals**
  - Military: orange/red missile trail + explosion flash on captures
  - Robots: cyan energy laser + digital impact burst
- **Study traps** (14 lines with GM tips)
- **Opening strategies** with teaching notes
- Next Move / Reset / Load Moves (paste UCI)
- Legal-move enforcement and gold highlight for suggested move

## Study Traps
- Scholar's Mate
- Fried Liver
- Legal's Mate
- Blackburne Shilling
- Elephant Trap (QGD)
- Lasker Trap (Albin)
- Damiano Trap
- Stafford Gambit
- Fishing Pole
- Noah's Ark
- Traxler Counter
- Cambridge Springs
- Budapest Trap
- Englund Gambit

## Roadmap
- Full 3D models (tanks / aircraft for Military, Transformers-style mechs for Robots)
- Richer attack particle systems and camera shake
- PGN import improvements

```bash
cargo run --release
```
