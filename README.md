# PixelPlanet Macroquad

Reusable Rust crates for generating and editing PixelPlanets-style pixel planets in Macroquad projects.

This project is inspired by Deep-Fold's MIT-licensed PixelPlanets Godot shaders:
https://github.com/Deep-Fold/PixelPlanets

## Crates

- `pixelplanet-core`: deterministic planet state, palettes, layers, and CPU image generation.
- `pixelplanet-macroquad`: Macroquad drawing and PNG/spritesheet/GIF export helpers.
- `pixelplanet-editor`: optional Macroquad immediate-mode editor UI.

## Run

```bash
cargo run -p pixelplanet-editor --example editor
cargo run -p pixelplanet-macroquad --example no_ui
```
