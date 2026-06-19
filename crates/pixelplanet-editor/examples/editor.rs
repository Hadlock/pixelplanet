use macroquad::prelude::*;
use pixelplanet_core::{PixelPlanet, PlanetConfig, PlanetType};
use pixelplanet_editor::Editor;
use pixelplanet_macroquad::PlanetRenderer;

#[macroquad::main("PixelPlanet Editor")]
async fn main() {
    let mut planet = PixelPlanet::new(PlanetType::TerranWet, PlanetConfig::default());
    let mut renderer = PlanetRenderer::new();
    let mut editor = Editor::new(&planet);

    loop {
        clear_background(BLACK);
        planet.set_time(get_time() as f32 * 0.15);
        editor.draw(&mut planet, &mut renderer);
        next_frame().await;
    }
}
