use pixelplanet_core::{PixelPlanet, PlanetConfig, PlanetType};
use pixelplanet_macroquad::save_png;

fn main() -> anyhow::Result<()> {
    for planet_type in [
        PlanetType::TerranWet,
        PlanetType::TerranDry,
        PlanetType::Islands,
        PlanetType::IceWorld,
    ] {
        let mut planet = PixelPlanet::new(planet_type, PlanetConfig::default());
        planet.set_pixels(128);
        planet.set_rotation(1.15);
        let file_name = format!(
            "/tmp/pixelplanet_{}.png",
            planet_type.display_name().replace(' ', "_").to_lowercase()
        );
        save_png(&planet.render(), file_name)?;
    }
    Ok(())
}
