use macroquad::prelude::*;
use pixelplanet_core::{PixelPlanet, PlanetConfig, PlanetType};
use pixelplanet_macroquad::PlanetRenderer;

#[macroquad::main("PixelPlanet no UI")]
async fn main() {
    let mut planet = PixelPlanet::new(PlanetType::TerranWet, PlanetConfig::default());
    let mut renderer = PlanetRenderer::new();

    loop {
        clear_background(Color::new(0.015, 0.015, 0.04, 1.0));
        planet.set_time(get_time() as f32 * 0.2);
        let area = Rect::new(0.0, 0.0, screen_width(), screen_height());
        renderer.draw_starfield(area, get_time() as f32);
        renderer.draw_preview(&planet, area);

        if is_key_pressed(KeyCode::Space) {
            planet.set_planet_type(planet.planet_type().next());
        }
        if is_key_pressed(KeyCode::R) {
            planet.randomize_seed();
        }
        if is_key_pressed(KeyCode::P) {
            let _ = renderer.export_png(&planet, "pixelplanet.png");
        }

        next_frame().await;
    }
}
