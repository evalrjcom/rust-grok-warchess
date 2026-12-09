# rust-grok-warchess

3D War Chess trainer — legal moves, theme animations, strategy + trap study.

## Study Traps (new)
- Scholar's Mate
- Fried Liver Attack
- Legal's Mate
- Blackburne Shilling Trap

Each loads the line and shows a tip. Step with **Next Move**.

## PGN / Move Loader
- **Load Moves** button → paste UCI moves (e.g. `e2e4 e7e5 g1f3`)
- Works with any space-separated UCI list
- Convert full PGN to UCI externally if needed (or paste the move text)

## Other Features
- Military tanks / Robot mechs
- Attack animations (missile / energy)
- Strategy openings with tips
- Next Move / Reset

```bash
cargo run --release
```
