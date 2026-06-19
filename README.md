# PixelPlanet Macroquad

Reusable Rust crates for generating and editing PixelPlanets-style pixel planets in Macroquad projects.

This is a (mostly) pixel-perfect, algorithmically exact Rust port of [Deep-Fold's](https://github.com/Deep-Fold) MIT-licensed PixelPlanets Godot shaders, using CPU-side rendering with macroquad for easy integration as a crate.

- Original author: Deep-Fold
- Itch.io demo: https://deep-fold.itch.io/pixel-planet-generator
- Original GitHub: https://github.com/Deep-Fold/PixelPlanets/tree/main

## Crates

- `pixelplanet-core`: deterministic planet state, palettes, layers, and CPU image generation (exact ports of all shaders, layers, noise, dither, time, rotation, etc.).
- `pixelplanet-macroquad`: Macroquad drawing and PNG/spritesheet/GIF export helpers.
- `pixelplanet-editor`: optional Macroquad immediate-mode editor UI.

## Run

```bash
cargo run -p pixelplanet-editor --example editor
cargo run -p pixelplanet-macroquad --example no_ui
cargo run -p pixelplanet-macroquad --example export_preview
```

## Screenshots (from original GDScript PixelPlanets, ~2:57-2:59pm PDT)

These are example outputs from the original Godot implementation for reference:

![Islands example](static/Screenshot_20260619_145715.png)

![Terran Wet example](static/Screenshot_20260619_145728.png)

![Ice World example](static/Screenshot_20260619_145740.png)

![Dry Terran example](static/Screenshot_20260619_145756.png)

![Lava World example](static/Screenshot_20260619_145820.png)

![Asteroid example](static/Screenshot_20260619_145845.png)

![Black Hole example](static/Screenshot_20260619_145904.png)

## Status

The port aims for bit-for-bit identical output for given seed/pixels/rotation/light/dither/time/palette/layer visibility.

All 12 planet types are implemented with exact noise functions, layer compositing, dither, spherify, time scaling (via get_multiplier + update_time equivalents), set_seed randoms (via PCG matching Godot), initial rotations from .tscn, etc.

See the code in `crates/pixelplanet-core/src/lib.rs` for the shader ports.

## License

MIT (same as original).


## Release

This is released as v1.0.0 on GitHub: https://github.com/Hadlock/pixelplanet/releases/tag/v1.0.0

See the [original work by Deep-Fold](https://github.com/Deep-Fold/PixelPlanets) for the GDScript source and inspiration.

