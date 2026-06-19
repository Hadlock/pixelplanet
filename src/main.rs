use macroquad::prelude::*;
use pixelplanet_core::{PixelPlanet, PlanetConfig, PlanetType};
use pixelplanet_editor::Editor;
use pixelplanet_macroquad::PlanetRenderer;

#[macroquad::main("PixelPlanet Editor")]
async fn main() {
    // Start with the exact same config as raven's stage 1 (TerranWet "planetoid")
    // so the initial view matches what you see in the game.
    let mut cfg = PlanetConfig::default();
    cfg.pixels = 180;
    cfg.seed = 1_234_567_890_123_456_789u64.wrapping_add(1 * 10007);
    cfg.rotation = 0.0;
    cfg.time = 0.0;
    cfg.dither = true;
    let mut planet = PixelPlanet::new(PlanetType::TerranWet, cfg);
    // raven forces rotation 0 then layers world_rotation on top via extra_rotation
    planet.set_rotation(0.0);

    let mut renderer = PlanetRenderer::new();
    let mut editor = Editor::new(&planet);

    loop {
        clear_background(BLACK);
        planet.set_time(get_time() as f32 * 0.15);
        editor.draw(&mut planet, &mut renderer);
        next_frame().await;
    }
}
