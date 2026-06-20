use anyhow::{Context, Result};
use macroquad::prelude::*;
use macroquad::window::miniquad::*;
use pixelplanet_core::{ImageData, PixelPlanet, PlanetType, Rgba};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

pub use pixelplanet_core;

const VERTEX_SHADER: &str = include_str!("../shaders/vertex.glsl");

// Layer fragment shaders (adapted from original PixelPlanets .gdshader)
const FRAG_LAND_RIVERS: &str = include_str!("../shaders/LandRivers.frag.glsl");
const FRAG_CLOUDS: &str = include_str!("../shaders/Clouds.frag.glsl");
const FRAG_PLANET_UNDER: &str = include_str!("../shaders/PlanetUnder.frag.glsl");
const FRAG_PLANET_LANDMASS: &str = include_str!("../shaders/PlanetLandmass.frag.glsl");
const FRAG_GAS_PLANET: &str = include_str!("../shaders/GasPlanet.frag.glsl");
const FRAG_NO_ATMOSPHERE: &str = include_str!("../shaders/NoAtmosphere.frag.glsl");
const FRAG_CRATERS: &str = include_str!("../shaders/Craters.frag.glsl");
const FRAG_LAVA_RIVERS: &str = include_str!("../shaders/Rivers.frag.glsl");
const FRAG_ASTEROIDS: &str = include_str!("../shaders/Asteroids.frag.glsl");
const FRAG_GALAXY: &str = include_str!("../shaders/Galaxy.frag.glsl");
const FRAG_BLACK_HOLE: &str = include_str!("../shaders/BlackHole.frag.glsl");
const FRAG_BLACK_HOLE_RING: &str = include_str!("../shaders/BlackHoleRing.frag.glsl");
const FRAG_GAS_LAYERS: &str = include_str!("../shaders/GasLayers.frag.glsl");
const FRAG_RING: &str = include_str!("../shaders/Ring.frag.glsl");
const FRAG_STAR_BLOBS: &str = include_str!("../shaders/StarBlobs.frag.glsl");
const FRAG_STAR: &str = include_str!("../shaders/Star.frag.glsl");
const FRAG_STAR_FLARES: &str = include_str!("../shaders/StarFlares.frag.glsl");

// Verification flag so we can prove at runtime we took the GPU path
static GPU_SHADER_PATH_ACTIVE: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Default)]
pub struct PlanetRenderer {
    background_seed: u64,
    // GPU materials for layers - loaded on demand
    land_rivers_mat: Option<Material>,
    clouds_mat: Option<Material>,
    planet_under_mat: Option<Material>,
    planet_landmass_mat: Option<Material>,
    gas_planet_mat: Option<Material>,
    no_atmosphere_ground_mat: Option<Material>,
    craters_mat: Option<Material>,
    lava_rivers_mat: Option<Material>,
    asteroid_mat: Option<Material>,
    galaxy_mat: Option<Material>,
    star_blobs_mat: Option<Material>,
    star_mat: Option<Material>,
    star_flares_mat: Option<Material>,
    black_hole_mat: Option<Material>,
    black_hole_ring_mat: Option<Material>,
    gas_layers_mat: Option<Material>,
    ring_mat: Option<Material>,
}

impl PlanetRenderer {
    pub fn new() -> Self {
        Self {
            background_seed: 0xC0DE_2026,
            ..Default::default()
        }
    }

    fn load_glsl_material(&mut self, fragment: &str, uniform_descs: Vec<UniformDesc>) -> Material {
        let shader_source = ShaderSource::Glsl {
            vertex: VERTEX_SHADER,
            fragment,
        };
        let pipeline_params = PipelineParams {
            color_blend: Some(BlendState::new(
                Equation::Add,
                BlendFactor::Value(BlendValue::SourceAlpha),
                BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
            )),
            ..Default::default()
        };
        load_material(
            shader_source,
            MaterialParams {
                uniforms: uniform_descs,
                pipeline_params,
                ..Default::default()
            },
        )
        .expect("failed to load planet layer material")
    }

    fn get_land_rivers_mat(&mut self) -> &Material {
        if self.land_rivers_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::new("rotation", UniformType::Float1),
                UniformDesc::new("light_origin", UniformType::Float2),
                UniformDesc::new("time_speed", UniformType::Float1),
                UniformDesc::new("dither_size", UniformType::Float1),
                UniformDesc::new("should_dither", UniformType::Int1),
                UniformDesc::new("light_border_1", UniformType::Float1),
                UniformDesc::new("light_border_2", UniformType::Float1),
                UniformDesc::new("river_cutoff", UniformType::Float1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 6),
                UniformDesc::new("size", UniformType::Float1),
                UniformDesc::new("OCTAVES", UniformType::Int1),
                UniformDesc::new("seed", UniformType::Float1),
                UniformDesc::new("time", UniformType::Float1),
            ];
            self.land_rivers_mat = Some(self.load_glsl_material(FRAG_LAND_RIVERS, uniforms));
        }
        self.land_rivers_mat.as_ref().unwrap()
    }

    // similar getters for other mats (abbrev for space, full in next edits)
    fn get_clouds_mat(&mut self) -> &Material {
        if self.clouds_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::new("rotation", UniformType::Float1),
                UniformDesc::new("cloud_cover", UniformType::Float1),
                UniformDesc::new("light_origin", UniformType::Float2),
                UniformDesc::new("time_speed", UniformType::Float1),
                UniformDesc::new("stretch", UniformType::Float1),
                UniformDesc::new("cloud_curve", UniformType::Float1),
                UniformDesc::new("light_border_1", UniformType::Float1),
                UniformDesc::new("light_border_2", UniformType::Float1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 4),
                UniformDesc::new("size", UniformType::Float1),
                UniformDesc::new("OCTAVES", UniformType::Int1),
                UniformDesc::new("seed", UniformType::Float1),
                UniformDesc::new("time", UniformType::Float1),
            ];
            self.clouds_mat = Some(self.load_glsl_material(FRAG_CLOUDS, uniforms));
        }
        self.clouds_mat.as_ref().unwrap()
    }

    fn get_planet_under_mat(&mut self) -> &Material {
        if self.planet_under_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::new("rotation", UniformType::Float1),
                UniformDesc::new("light_origin", UniformType::Float2),
                UniformDesc::new("time_speed", UniformType::Float1),
                UniformDesc::new("light_border_1", UniformType::Float1),
                UniformDesc::new("light_border_2", UniformType::Float1),
                UniformDesc::new("land_cutoff", UniformType::Float1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 3),
                UniformDesc::new("size", UniformType::Float1),
                UniformDesc::new("OCTAVES", UniformType::Int1),
                UniformDesc::new("seed", UniformType::Float1),
                UniformDesc::new("time", UniformType::Float1),
            ];
            self.planet_under_mat = Some(self.load_glsl_material(FRAG_PLANET_UNDER, uniforms));
        }
        self.planet_under_mat.as_ref().unwrap()
    }

    fn get_planet_landmass_mat(&mut self) -> &Material {
        if self.planet_landmass_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::new("rotation", UniformType::Float1),
                UniformDesc::new("light_origin", UniformType::Float2),
                UniformDesc::new("time_speed", UniformType::Float1),
                UniformDesc::new("dither_size", UniformType::Float1),
                UniformDesc::new("should_dither", UniformType::Int1),
                UniformDesc::new("light_border_1", UniformType::Float1),
                UniformDesc::new("light_border_2", UniformType::Float1),
                UniformDesc::new("land_cutoff", UniformType::Float1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 4),
                UniformDesc::new("size", UniformType::Float1),
                UniformDesc::new("OCTAVES", UniformType::Int1),
                UniformDesc::new("seed", UniformType::Float1),
                UniformDesc::new("time", UniformType::Float1),
            ];
            self.planet_landmass_mat = Some(self.load_glsl_material(FRAG_PLANET_LANDMASS, uniforms));
        }
        self.planet_landmass_mat.as_ref().unwrap()
    }

    fn get_gas_planet_mat(&mut self) -> &Material {
        if self.gas_planet_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::new("rotation", UniformType::Float1),
                UniformDesc::new("cloud_cover", UniformType::Float1),
                UniformDesc::new("light_origin", UniformType::Float2),
                UniformDesc::new("time_speed", UniformType::Float1),
                UniformDesc::new("stretch", UniformType::Float1),
                UniformDesc::new("cloud_curve", UniformType::Float1),
                UniformDesc::new("light_border_1", UniformType::Float1),
                UniformDesc::new("light_border_2", UniformType::Float1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 4),
                UniformDesc::new("size", UniformType::Float1),
                UniformDesc::new("OCTAVES", UniformType::Int1),
                UniformDesc::new("seed", UniformType::Float1),
                UniformDesc::new("time", UniformType::Float1),
            ];
            self.gas_planet_mat = Some(self.load_glsl_material(FRAG_GAS_PLANET, uniforms));
        }
        self.gas_planet_mat.as_ref().unwrap()
    }

    fn get_no_atmosphere_ground_mat(&mut self) -> &Material {
        if self.no_atmosphere_ground_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::new("rotation", UniformType::Float1),
                UniformDesc::new("light_origin", UniformType::Float2),
                UniformDesc::new("time_speed", UniformType::Float1),
                UniformDesc::new("dither_size", UniformType::Float1),
                UniformDesc::new("should_dither", UniformType::Int1),
                UniformDesc::new("light_border_1", UniformType::Float1),
                UniformDesc::new("light_border_2", UniformType::Float1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 3),
                UniformDesc::new("size", UniformType::Float1),
                UniformDesc::new("OCTAVES", UniformType::Int1),
                UniformDesc::new("seed", UniformType::Float1),
                UniformDesc::new("time", UniformType::Float1),
            ];
            self.no_atmosphere_ground_mat = Some(self.load_glsl_material(FRAG_NO_ATMOSPHERE, uniforms));
        }
        self.no_atmosphere_ground_mat.as_ref().unwrap()
    }

    fn get_craters_mat(&mut self) -> &Material {
        if self.craters_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::new("rotation", UniformType::Float1),
                UniformDesc::new("light_origin", UniformType::Float2),
                UniformDesc::new("time_speed", UniformType::Float1),
                UniformDesc::new("dither_size", UniformType::Float1),
                UniformDesc::new("should_dither", UniformType::Int1),
                UniformDesc::new("light_border", UniformType::Float1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 2),
                UniformDesc::new("size", UniformType::Float1),
                UniformDesc::new("seed", UniformType::Float1),
                UniformDesc::new("time", UniformType::Float1),
            ];
            self.craters_mat = Some(self.load_glsl_material(FRAG_CRATERS, uniforms));
        }
        self.craters_mat.as_ref().unwrap()
    }

    fn get_lava_rivers_mat(&mut self) -> &Material {
        if self.lava_rivers_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::new("rotation", UniformType::Float1),
                UniformDesc::new("light_origin", UniformType::Float2),
                UniformDesc::new("time_speed", UniformType::Float1),
                UniformDesc::new("light_border_1", UniformType::Float1),
                UniformDesc::new("light_border_2", UniformType::Float1),
                UniformDesc::new("river_cutoff", UniformType::Float1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 3),
                UniformDesc::new("size", UniformType::Float1),
                UniformDesc::new("OCTAVES", UniformType::Int1),
                UniformDesc::new("seed", UniformType::Float1),
                UniformDesc::new("time", UniformType::Float1),
            ];
            self.lava_rivers_mat = Some(self.load_glsl_material(FRAG_LAVA_RIVERS, uniforms));
        }
        self.lava_rivers_mat.as_ref().unwrap()
    }

    fn get_asteroid_mat(&mut self) -> &Material {
        if self.asteroid_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::new("rotation", UniformType::Float1),
                UniformDesc::new("light_origin", UniformType::Float2),
                UniformDesc::new("time_speed", UniformType::Float1),
                UniformDesc::new("dither_size", UniformType::Float1),
                UniformDesc::new("should_dither", UniformType::Int1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 3),
                UniformDesc::new("size", UniformType::Float1),
                UniformDesc::new("OCTAVES", UniformType::Int1),
                UniformDesc::new("seed", UniformType::Float1),
                UniformDesc::new("time", UniformType::Float1),
            ];
            self.asteroid_mat = Some(self.load_glsl_material(FRAG_ASTEROIDS, uniforms));
        }
        self.asteroid_mat.as_ref().unwrap()
    }

    fn get_galaxy_mat(&mut self) -> &Material {
        if self.galaxy_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::new("rotation", UniformType::Float1),
                UniformDesc::new("time_speed", UniformType::Float1),
                UniformDesc::new("dither_size", UniformType::Float1),
                UniformDesc::new("should_dither", UniformType::Int1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 7),
                UniformDesc::new("size", UniformType::Float1),
                UniformDesc::new("OCTAVES", UniformType::Int1),
                UniformDesc::new("seed", UniformType::Float1),
                UniformDesc::new("time", UniformType::Float1),
                UniformDesc::new("tilt", UniformType::Float1),
                UniformDesc::new("n_layers", UniformType::Float1),
                UniformDesc::new("layer_height", UniformType::Float1),
                UniformDesc::new("zoom", UniformType::Float1),
                UniformDesc::new("swirl", UniformType::Float1),
                UniformDesc::new("num_frames", UniformType::Float1),
            ];
            self.galaxy_mat = Some(self.load_glsl_material(FRAG_GALAXY, uniforms));
        }
        self.galaxy_mat.as_ref().unwrap()
    }

    fn get_black_hole_mat(&mut self) -> &Material {
        if self.black_hole_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 3),
                UniformDesc::new("radius", UniformType::Float1),
                UniformDesc::new("light_width", UniformType::Float1),
            ];
            self.black_hole_mat = Some(self.load_glsl_material(FRAG_BLACK_HOLE, uniforms));
        }
        self.black_hole_mat.as_ref().unwrap()
    }

    fn get_black_hole_ring_mat(&mut self) -> &Material {
        if self.black_hole_ring_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::new("rotation", UniformType::Float1),
                UniformDesc::new("light_origin", UniformType::Float2),
                UniformDesc::new("time_speed", UniformType::Float1),
                UniformDesc::new("disk_width", UniformType::Float1),
                UniformDesc::new("ring_perspective", UniformType::Float1),
                UniformDesc::new("should_dither", UniformType::Int1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 5),
                UniformDesc::new("n_colors", UniformType::Int1),
                UniformDesc::new("size", UniformType::Float1),
                UniformDesc::new("OCTAVES", UniformType::Int1),
                UniformDesc::new("seed", UniformType::Float1),
                UniformDesc::new("time", UniformType::Float1),
            ];
            self.black_hole_ring_mat = Some(self.load_glsl_material(FRAG_BLACK_HOLE_RING, uniforms));
        }
        self.black_hole_ring_mat.as_ref().unwrap()
    }

    fn get_gas_layers_mat(&mut self) -> &Material {
        if self.gas_layers_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::new("rotation", UniformType::Float1),
                UniformDesc::new("cloud_cover", UniformType::Float1),
                UniformDesc::new("light_origin", UniformType::Float2),
                UniformDesc::new("time_speed", UniformType::Float1),
                UniformDesc::new("stretch", UniformType::Float1),
                UniformDesc::new("cloud_curve", UniformType::Float1),
                UniformDesc::new("light_border_1", UniformType::Float1),
                UniformDesc::new("light_border_2", UniformType::Float1),
                UniformDesc::new("bands", UniformType::Float1),
                UniformDesc::new("should_dither", UniformType::Int1),
                UniformDesc::new("n_colors", UniformType::Int1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 3),
                UniformDesc::array(UniformDesc::new("dark_colors", UniformType::Float4), 3),
                UniformDesc::new("size", UniformType::Float1),
                UniformDesc::new("OCTAVES", UniformType::Int1),
                UniformDesc::new("seed", UniformType::Float1),
                UniformDesc::new("time", UniformType::Float1),
            ];
            self.gas_layers_mat = Some(self.load_glsl_material(FRAG_GAS_LAYERS, uniforms));
        }
        self.gas_layers_mat.as_ref().unwrap()
    }

    fn get_ring_mat(&mut self) -> &Material {
        if self.ring_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::new("rotation", UniformType::Float1),
                UniformDesc::new("light_origin", UniformType::Float2),
                UniformDesc::new("time_speed", UniformType::Float1),
                UniformDesc::new("light_border_1", UniformType::Float1),
                UniformDesc::new("light_border_2", UniformType::Float1),
                UniformDesc::new("ring_width", UniformType::Float1),
                UniformDesc::new("ring_perspective", UniformType::Float1),
                UniformDesc::new("scale_rel_to_planet", UniformType::Float1),
                UniformDesc::new("should_dither", UniformType::Int1),
                UniformDesc::new("n_colors", UniformType::Int1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 3),
                UniformDesc::array(UniformDesc::new("dark_colors", UniformType::Float4), 3),
                UniformDesc::new("size", UniformType::Float1),
                UniformDesc::new("OCTAVES", UniformType::Int1),
                UniformDesc::new("seed", UniformType::Float1),
                UniformDesc::new("time", UniformType::Float1),
            ];
            self.ring_mat = Some(self.load_glsl_material(FRAG_RING, uniforms));
        }
        self.ring_mat.as_ref().unwrap()
    }

    fn get_star_blobs_mat(&mut self) -> &Material {
        if self.star_blobs_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::new("rotation", UniformType::Float1),
                UniformDesc::new("time_speed", UniformType::Float1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 1),
                UniformDesc::new("size", UniformType::Float1),
                UniformDesc::new("OCTAVES", UniformType::Int1),
                UniformDesc::new("seed", UniformType::Float1),
                UniformDesc::new("time", UniformType::Float1),
                UniformDesc::new("circle_amount", UniformType::Float1),
                UniformDesc::new("circle_size", UniformType::Float1),
            ];
            self.star_blobs_mat = Some(self.load_glsl_material(FRAG_STAR_BLOBS, uniforms));
        }
        self.star_blobs_mat.as_ref().unwrap()
    }

    fn get_star_mat(&mut self) -> &Material {
        if self.star_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::new("rotation", UniformType::Float1),
                UniformDesc::new("time_speed", UniformType::Float1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 4),
                UniformDesc::new("n_colors", UniformType::Int1),
                UniformDesc::new("should_dither", UniformType::Int1),
                UniformDesc::new("size", UniformType::Float1),
                UniformDesc::new("OCTAVES", UniformType::Int1),
                UniformDesc::new("seed", UniformType::Float1),
                UniformDesc::new("time", UniformType::Float1),
                UniformDesc::new("TILES", UniformType::Float1),
            ];
            self.star_mat = Some(self.load_glsl_material(FRAG_STAR, uniforms));
        }
        self.star_mat.as_ref().unwrap()
    }

    fn get_star_flares_mat(&mut self) -> &Material {
        if self.star_flares_mat.is_none() {
            let uniforms = vec![
                UniformDesc::new("pixels", UniformType::Float1),
                UniformDesc::new("rotation", UniformType::Float1),
                UniformDesc::new("time_speed", UniformType::Float1),
                UniformDesc::array(UniformDesc::new("colors", UniformType::Float4), 2),
                UniformDesc::new("should_dither", UniformType::Int1),
                UniformDesc::new("storm_width", UniformType::Float1),
                UniformDesc::new("storm_dither_width", UniformType::Float1),
                UniformDesc::new("scale", UniformType::Float1),
                UniformDesc::new("seed", UniformType::Float1),
                UniformDesc::new("circle_amount", UniformType::Float1),
                UniformDesc::new("circle_scale", UniformType::Float1),
                UniformDesc::new("size", UniformType::Float1),
                UniformDesc::new("OCTAVES", UniformType::Int1),
                UniformDesc::new("time", UniformType::Float1),
            ];
            self.star_flares_mat = Some(self.load_glsl_material(FRAG_STAR_FLARES, uniforms));
        }
        self.star_flares_mat.as_ref().unwrap()
    }

    pub fn draw_preview(&mut self, planet: &PixelPlanet, rect: Rect) {
        self.draw_preview_ex(planet, rect, 0.0);
    }

    /// Like draw_preview but with extra object rotation (in radians) added to the shader
    /// "rotation" uniform for layers that support it. This allows spinning the planet
    /// features on screen (equivalent to the old draw_texture_ex rotation for round planets)
    /// without baking it into the planet's internal config.rotation.
    pub fn draw_preview_ex(&mut self, planet: &PixelPlanet, rect: Rect, extra_rotation: f32) {
        // GPU path: fast real-time, pixelates inside shader to match CPU render()
        if !GPU_SHADER_PATH_ACTIVE.load(Ordering::Relaxed) {
            println!(">>> VERIFY: draw_preview_ex -> draw_planet_layers (GPU SHADERS via macroquad Materials).");
            println!(">>> This is the LIVE PREVIEW path. Exports still use CPU render() intentionally.");
            println!(">>> Look for the green 'GPU SHADER ACTIVE' text in the top-left of the planet area.");
            GPU_SHADER_PATH_ACTIVE.store(true, Ordering::Relaxed);
        }

        let sz = rect.w.min(rect.h);
        let x = rect.x + (rect.w - sz) * 0.5;
        let y = rect.y + (rect.h - sz) * 0.5;
        let draw_r = Rect::new(x, y, sz, sz);
        self.draw_planet_layers(planet, draw_r, extra_rotation);

        // Visual confirmation label overlaid on the planet rect (top-left)
        // This text ONLY appears when we took the GPU Materials path.
        draw_text_ex(
            "GPU SHADER ACTIVE",
            x + 4.0,
            y + 14.0,
            TextParams {
                font_size: 14,
                color: Color::new(0.0, 1.0, 0.3, 0.95),
                ..Default::default()
            },
        );
    }

    /// Draw the planet using GPU shaders (stacked layers with alpha, back to front).
    /// Matches the layer order and tscn params from the CPU ports in core.
    fn draw_planet_layers(&mut self, planet: &PixelPlanet, r: Rect, extra_rotation: f32) {
        let cfg = planet.config();
        let p = cfg.pixels as f32;
        let base_rot = cfg.rotation;
        let light = cfg.light;
        let t = cfg.time;
        let dith = if cfg.dither { 1i32 } else { 0i32 };
        let cc = planet.cloud_cover();
        let cols = planet.palette().colors();
        let to_vec4 = |c: &Rgba| vec4(c.r as f32 / 255.0, c.g as f32 / 255.0, c.b as f32 / 255.0, c.a as f32 / 255.0);
        let layers = planet.layers();
        let vis = |i: usize| layers.get(i).map(|l| l.visible).unwrap_or(false);

        // dispatch by type, draw visible layers back-to-front
        match planet.planet_type() {
            PlanetType::TerranWet => {
                if vis(0) {
                    let mat = self.get_land_rivers_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("light_origin", light);
                    mat.set_uniform("time_speed", 0.2f32);
                    mat.set_uniform("dither_size", 3.951f32);
                    mat.set_uniform("should_dither", dith);
                    mat.set_uniform("light_border_1", 0.287f32);
                    mat.set_uniform("light_border_2", 0.476f32);
                    mat.set_uniform("river_cutoff", 0.368f32);
                    let cs: [Vec4; 6] = [
                        to_vec4(&cols[0]), to_vec4(&cols[1]), to_vec4(&cols[2]), to_vec4(&cols[3]), to_vec4(&cols[4]), to_vec4(&cols[5]),
                    ];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 4.6f32);
                    mat.set_uniform("OCTAVES", 6i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
                if vis(1) {
                    let mat = self.get_clouds_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("cloud_cover", cc);
                    mat.set_uniform("light_origin", light);
                    mat.set_uniform("time_speed", 0.14f32);
                    mat.set_uniform("stretch", 2.0f32);
                    mat.set_uniform("cloud_curve", 1.3f32);
                    mat.set_uniform("light_border_1", 0.52f32);
                    mat.set_uniform("light_border_2", 0.62f32);
                    let cs: [Vec4; 4] = [to_vec4(&cols[6]), to_vec4(&cols[7]), to_vec4(&cols[8]), to_vec4(&cols[9])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 7.315f32);
                    mat.set_uniform("OCTAVES", 2i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
            }
            PlanetType::TerranDry => {
                if vis(0) {
                    let mat = self.get_planet_landmass_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("light_origin", light);
                    mat.set_uniform("time_speed", 0.2f32);
                    mat.set_uniform("dither_size", 3.0f32);
                    mat.set_uniform("should_dither", dith);
                    mat.set_uniform("light_border_1", 0.4f32);
                    mat.set_uniform("light_border_2", 0.5f32);
                    mat.set_uniform("land_cutoff", 0.15f32);
                    let cs: [Vec4; 4] = [to_vec4(&cols[0]), to_vec4(&cols[1]), to_vec4(&cols[2]), to_vec4(&cols[3])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 5.0f32);
                    mat.set_uniform("OCTAVES", 6i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
            }
            PlanetType::Islands => {
                if vis(0) {
                    let mat = self.get_planet_under_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("light_origin", light);
                    mat.set_uniform("time_speed", 0.2f32);
                    mat.set_uniform("light_border_1", 0.4f32);
                    mat.set_uniform("light_border_2", 0.6f32);
                    mat.set_uniform("land_cutoff", 0.2f32);
                    let cs: [Vec4; 3] = [to_vec4(&cols[0]), to_vec4(&cols[1]), to_vec4(&cols[2])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 5.228f32);
                    mat.set_uniform("OCTAVES", 3i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
                if vis(1) {
                    let mat = self.get_planet_landmass_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("light_origin", light);
                    mat.set_uniform("time_speed", 0.16f32);
                    mat.set_uniform("dither_size", 3.0f32);
                    mat.set_uniform("should_dither", dith);
                    mat.set_uniform("light_border_1", 0.32f32);
                    mat.set_uniform("light_border_2", 0.534f32);
                    mat.set_uniform("land_cutoff", 0.633f32);
                    let cs: [Vec4; 4] = [to_vec4(&cols[3]), to_vec4(&cols[4]), to_vec4(&cols[5]), to_vec4(&cols[6])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 4.292f32);
                    mat.set_uniform("OCTAVES", 6i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
                if vis(2) {
                    let mat = self.get_clouds_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("cloud_cover", cc);
                    mat.set_uniform("light_origin", light);
                    mat.set_uniform("time_speed", 0.16f32);
                    mat.set_uniform("stretch", 2.0f32);
                    mat.set_uniform("cloud_curve", 1.3f32);
                    mat.set_uniform("light_border_1", 0.52f32);
                    mat.set_uniform("light_border_2", 0.62f32);
                    let cs: [Vec4; 4] = [to_vec4(&cols[7]), to_vec4(&cols[8]), to_vec4(&cols[9]), to_vec4(&cols[10])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 7.745f32);
                    mat.set_uniform("OCTAVES", 2i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
            }
            PlanetType::NoAtmosphere => {
                if vis(0) {
                    let mat = self.get_no_atmosphere_ground_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("light_origin", light);
                    mat.set_uniform("time_speed", 0.32f32);
                    mat.set_uniform("dither_size", 5.0f32);
                    mat.set_uniform("should_dither", dith);
                    mat.set_uniform("light_border_1", 0.615f32);
                    mat.set_uniform("light_border_2", 0.729f32);
                    let cs: [Vec4; 3] = [to_vec4(&cols[0]), to_vec4(&cols[1]), to_vec4(&cols[2])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 8.0f32);
                    mat.set_uniform("OCTAVES", 4i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
                if vis(1) {
                    let mat = self.get_craters_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("light_origin", light);
                    mat.set_uniform("time_speed", 0.2f32);
                    mat.set_uniform("dither_size", 5.0f32);
                    mat.set_uniform("should_dither", dith);
                    mat.set_uniform("light_border", 0.465f32);
                    let cs: [Vec4; 2] = [to_vec4(&cols[3]), to_vec4(&cols[4])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 5.0f32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
            }
            PlanetType::GasGiant1 => {
                if vis(0) {
                    let mat = self.get_gas_planet_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("cloud_cover", 0.0f32);  // first cloud layer in GasPlanet tscn/CPU is fixed cover 0
                    mat.set_uniform("light_origin", light);
                    mat.set_uniform("time_speed", 0.09f32);
                    mat.set_uniform("stretch", 1.0f32);
                    mat.set_uniform("cloud_curve", 1.3f32);
                    mat.set_uniform("light_border_1", 0.692f32);
                    mat.set_uniform("light_border_2", 0.666f32);
                    let cs: [Vec4; 4] = [to_vec4(&cols[0]), to_vec4(&cols[1]), to_vec4(&cols[2]), to_vec4(&cols[3])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 9.0f32);
                    mat.set_uniform("OCTAVES", 5i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
                if vis(1) {
                    let mat = self.get_clouds_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("cloud_cover", cc);
                    mat.set_uniform("light_origin", light);
                    mat.set_uniform("time_speed", 0.09f32);
                    mat.set_uniform("stretch", 1.0f32);
                    mat.set_uniform("cloud_curve", 1.3f32);
                    mat.set_uniform("light_border_1", 0.439f32);
                    mat.set_uniform("light_border_2", 0.746f32);
                    let cs: [Vec4; 4] = [to_vec4(&cols[4]), to_vec4(&cols[5]), to_vec4(&cols[6]), to_vec4(&cols[7])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 9.0f32);
                    mat.set_uniform("OCTAVES", 5i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
            }
            PlanetType::GasGiant2 => {
                if vis(0) {
                    let mat = self.get_gas_layers_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("cloud_cover", cc);
                    mat.set_uniform("light_origin", light);
                    mat.set_uniform("time_speed", 0.08f32);
                    mat.set_uniform("stretch", 1.0f32);
                    mat.set_uniform("cloud_curve", 1.0f32);
                    mat.set_uniform("light_border_1", 0.4f32);
                    mat.set_uniform("light_border_2", 0.6f32);
                    mat.set_uniform("bands", 0.892f32);
                    mat.set_uniform("should_dither", dith);
                    mat.set_uniform("n_colors", 3i32);
                    let cs: [Vec4; 3] = [to_vec4(&cols[0]), to_vec4(&cols[1]), to_vec4(&cols[2])];
                    mat.set_uniform_array("colors", &cs);
                    let ds: [Vec4; 3] = [to_vec4(&cols[3]), to_vec4(&cols[4]), to_vec4(&cols[5])];
                    mat.set_uniform_array("dark_colors", &ds);
                    mat.set_uniform("size", 10.107f32);
                    mat.set_uniform("OCTAVES", 5i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
                if vis(1) {
                    let mat = self.get_ring_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation + 0.251);
                    mat.set_uniform("light_origin", light);
                    mat.set_uniform("time_speed", 0.251f32);
                    mat.set_uniform("light_border_1", 0.0f32);
                    mat.set_uniform("light_border_2", 0.0f32);
                    mat.set_uniform("ring_width", 0.1f32);
                    mat.set_uniform("ring_perspective", 14.0f32);
                    mat.set_uniform("scale_rel_to_planet", 1.0f32);
                    mat.set_uniform("should_dither", dith);
                    mat.set_uniform("n_colors", 3i32);
                    let cs: [Vec4; 3] = [to_vec4(&cols[0]), to_vec4(&cols[1]), to_vec4(&cols[2])];
                    mat.set_uniform_array("colors", &cs);
                    let ds: [Vec4; 3] = [to_vec4(&cols[3]), to_vec4(&cols[4]), to_vec4(&cols[5])];
                    mat.set_uniform_array("dark_colors", &ds);
                    mat.set_uniform("size", 6.598f32);
                    mat.set_uniform("OCTAVES", 3i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
            }
            PlanetType::IceWorld => {
                let ice_light = [0.3f32, 0.3f32];
                if vis(0) {
                    let mat = self.get_planet_landmass_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("light_origin", ice_light);
                    mat.set_uniform("time_speed", 0.08f32);
                    mat.set_uniform("dither_size", 3.0f32);
                    mat.set_uniform("should_dither", dith);
                    mat.set_uniform("light_border_1", 0.4f32);
                    mat.set_uniform("light_border_2", 0.55f32);
                    mat.set_uniform("land_cutoff", 0.4f32);
                    let cs: [Vec4; 4] = [to_vec4(&cols[0]), to_vec4(&cols[1]), to_vec4(&cols[2]), to_vec4(&cols[3])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 5.0f32);
                    mat.set_uniform("OCTAVES", 6i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
                if vis(1) {
                    let mat = self.get_planet_landmass_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("light_origin", ice_light);
                    mat.set_uniform("time_speed", 0.08f32);
                    mat.set_uniform("dither_size", 3.0f32);
                    mat.set_uniform("should_dither", dith);
                    mat.set_uniform("light_border_1", 0.45f32);
                    mat.set_uniform("light_border_2", 0.6f32);
                    mat.set_uniform("land_cutoff", 0.55f32);
                    let cs: [Vec4; 4] = [to_vec4(&cols[4]), to_vec4(&cols[5]), to_vec4(&cols[6]), to_vec4(&cols[7])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 5.0f32);
                    mat.set_uniform("OCTAVES", 6i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
                if vis(2) {
                    let mat = self.get_clouds_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("cloud_cover", cc);
                    mat.set_uniform("light_origin", ice_light);
                    mat.set_uniform("time_speed", 0.08f32);
                    mat.set_uniform("stretch", 2.5f32);
                    mat.set_uniform("cloud_curve", 1.0f32);
                    mat.set_uniform("light_border_1", 0.566f32);
                    mat.set_uniform("light_border_2", 0.781f32);
                    let cs: [Vec4; 4] = [to_vec4(&cols[8]), to_vec4(&cols[9]), to_vec4(&cols[6]), to_vec4(&cols[7])]; // reuse-ish
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 4.0f32);
                    mat.set_uniform("OCTAVES", 4i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
            }
            PlanetType::LavaWorld => {
                if vis(0) {
                    let mat = self.get_no_atmosphere_ground_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("light_origin", light);
                    mat.set_uniform("time_speed", 0.4f32);
                    mat.set_uniform("dither_size", 3.5f32);
                    mat.set_uniform("should_dither", dith);
                    mat.set_uniform("light_border_1", 0.4f32);
                    mat.set_uniform("light_border_2", 0.6f32);
                    let cs: [Vec4; 3] = [to_vec4(&cols[0]), to_vec4(&cols[1]), to_vec4(&cols[2])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 10.0f32);
                    mat.set_uniform("OCTAVES", 3i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
                if vis(1) {
                    let mat = self.get_craters_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("light_origin", light);
                    mat.set_uniform("time_speed", 0.16f32);
                    mat.set_uniform("dither_size", 3.5f32);
                    mat.set_uniform("should_dither", dith);
                    mat.set_uniform("light_border", 0.4f32);
                    let cs: [Vec4; 2] = [to_vec4(&cols[3]), to_vec4(&cols[4])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 3.5f32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
                if vis(2) {
                    let mat = self.get_lava_rivers_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("light_origin", light);
                    mat.set_uniform("time_speed", 0.4f32); // matches CPU port effective time coeff *0.4 inside lava_rivers_shader
                    mat.set_uniform("light_border_1", 0.019f32);
                    mat.set_uniform("light_border_2", 0.036f32);
                    mat.set_uniform("river_cutoff", 0.579f32);
                    let cs: [Vec4; 3] = [
                        to_vec4(&cols[5]), to_vec4(&cols[6]), to_vec4(&cols[7]),
                    ];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 10.0f32);
                    mat.set_uniform("OCTAVES", 4i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
            }
            PlanetType::Asteroid => {
                if vis(0) {
                    let mat = self.get_asteroid_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("light_origin", light);
                    mat.set_uniform("time_speed", 0.2f32);
                    mat.set_uniform("dither_size", 3.0f32);
                    mat.set_uniform("should_dither", dith);
                    let cs: [Vec4; 3] = [to_vec4(&cols[0]), to_vec4(&cols[1]), to_vec4(&cols[2])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 5.294f32);
                    mat.set_uniform("OCTAVES", 2i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
            }
            PlanetType::BlackHole => {
                if vis(0) {
                    let mat = self.get_black_hole_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    let cs: [Vec4; 3] = [to_vec4(&cols[0]), to_vec4(&cols[1]), to_vec4(&cols[2])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("radius", 0.4f32);
                    mat.set_uniform("light_width", 0.05f32);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
                if vis(1) {
                    let mat = self.get_black_hole_ring_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", 300.0f32);
                    mat.set_uniform("rotation", 0.766f32 + extra_rotation);
                    mat.set_uniform("light_origin", vec2(0.607, 0.444));
                    mat.set_uniform("time_speed", 0.2f32);
                    mat.set_uniform("disk_width", 0.065f32);
                    mat.set_uniform("ring_perspective", 14.0f32);
                    mat.set_uniform("should_dither", dith);
                    let cs: [Vec4; 5] = [
                        to_vec4(&cols[0]),to_vec4(&cols[1]),to_vec4(&cols[2]),to_vec4(&cols[3]),to_vec4(&cols[4]),
                    ];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("n_colors", 5i32);
                    mat.set_uniform("size", 6.598f32);
                    mat.set_uniform("OCTAVES", 3i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
            }
            PlanetType::Galaxy => {
                if vis(0) {
                    let mat = self.get_galaxy_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("time_speed", 1.0f32);
                    mat.set_uniform("dither_size", 2.0f32);
                    mat.set_uniform("should_dither", dith);
                    let cs: [Vec4; 7] = [
                        to_vec4(&cols[0]),to_vec4(&cols[1]),to_vec4(&cols[2]),to_vec4(&cols[3]),
                        to_vec4(&cols[4]),to_vec4(&cols[5]),to_vec4(&cols[6]),
                    ];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 7.0f32);
                    mat.set_uniform("OCTAVES", 1i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    mat.set_uniform("tilt", 3.0f32);
                    mat.set_uniform("n_layers", 4.0f32);
                    mat.set_uniform("layer_height", 0.4f32);
                    mat.set_uniform("zoom", 1.375f32);
                    mat.set_uniform("swirl", -9.0f32);
                    mat.set_uniform("num_frames", 6.0f32);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
            }
            PlanetType::Star => {
                // blobs, body (half res), flares
                if vis(0) {
                    let mat = self.get_star_blobs_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("time_speed", 0.1f32);
                    let cs: [Vec4; 1] = [to_vec4(&cols[0])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("size", 4.93f32);
                    mat.set_uniform("OCTAVES", 4i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    mat.set_uniform("circle_amount", 0.5f32);
                    mat.set_uniform("circle_size", 1.0f32);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
                if vis(1) {
                    let mat = self.get_star_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p * 0.5);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("time_speed", 0.04f32);
                    let cs: [Vec4; 4] = [to_vec4(&cols[0]),to_vec4(&cols[1]),to_vec4(&cols[2]),to_vec4(&cols[3])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("n_colors", 4i32);
                    mat.set_uniform("should_dither", dith);
                    mat.set_uniform("size", 4.463f32);
                    mat.set_uniform("OCTAVES", 4i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    mat.set_uniform("TILES", 1.0f32);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
                if vis(2) {
                    let mat = self.get_star_flares_mat();
                    gl_use_material(mat);
                    mat.set_uniform("pixels", p);
                    mat.set_uniform("rotation", base_rot + extra_rotation);
                    mat.set_uniform("time_speed", 0.06f32);
                    let cs: [Vec4; 2] = [to_vec4(&cols[0]),to_vec4(&cols[1])];
                    mat.set_uniform_array("colors", &cs);
                    mat.set_uniform("should_dither", dith);
                    mat.set_uniform("storm_width", 0.2f32);
                    mat.set_uniform("storm_dither_width", 0.1f32);
                    mat.set_uniform("scale", 1.0f32);
                    mat.set_uniform("circle_amount", 0.5f32);
                    mat.set_uniform("circle_scale", 1.0f32);
                    mat.set_uniform("size", 50.0f32);
                    mat.set_uniform("OCTAVES", 4i32);
                    mat.set_uniform("seed", ((cfg.seed % 1000) as f32) / 100.0);
                    mat.set_uniform("time", t);
                    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
                    gl_use_default_material();
                }
            }
        }
    }

    pub fn draw_starfield(&self, rect: Rect, time: f32) {
        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            Color::new(0.015, 0.015, 0.04, 1.0),
        );
        let count = (rect.w * rect.h / 4500.0).max(40.0) as u32;
        for i in 0..count {
            let rx = hash01(self.background_seed ^ i as u64);
            let ry = hash01(self.background_seed ^ (i as u64).wrapping_mul(31));
            let twinkle = 0.55 + 0.45 * (time * 2.0 + i as f32).sin().abs();
            let x = rect.x + rx * rect.w;
            let y = rect.y + ry * rect.h;
            let size = if i % 11 == 0 { 2.0 } else { 1.0 };
            draw_rectangle(
                x.floor(),
                y.floor(),
                size,
                size,
                Color::new(0.45 * twinkle, 0.9 * twinkle, twinkle, 1.0),
            );
        }
    }

    pub fn export_png<P: AsRef<Path>>(&self, planet: &PixelPlanet, path: P) -> Result<()> {
        save_png(&planet.render(), path)
    }

    pub fn export_spritesheet<P: AsRef<Path>>(
        &self,
        planet: &PixelPlanet,
        columns: u32,
        rows: u32,
        margin: u32,
        path: P,
    ) -> Result<()> {
        let columns = columns.max(1);
        let rows = rows.max(1);
        let frame_count = columns * rows;
        let frame_size = planet.output_size();
        let width = columns * frame_size + (columns + 1) * margin;
        let height = rows * frame_size + (rows + 1) * margin;
        let mut output = vec![0u8; (width * height * 4) as usize];

        for frame in 0..frame_count {
            let mut frame_planet = planet.clone();
            let denom = frame_count.saturating_sub(1).max(1) as f32;
            frame_planet.set_time(frame as f32 / denom);
            let image = frame_planet.render();
            let dst_x = margin + (frame % columns) * (frame_size + margin);
            let dst_y = margin + (frame / columns) * (frame_size + margin);
            blit(&image, &mut output, width, dst_x, dst_y);
        }

        image::save_buffer_with_format(
            path.as_ref(),
            &output,
            width,
            height,
            image::ColorType::Rgba8,
            image::ImageFormat::Png,
        )
        .with_context(|| format!("failed to save spritesheet to {}", path.as_ref().display()))
    }

    #[cfg(feature = "gif")]
    pub fn export_gif<P: AsRef<Path>>(
        &self,
        planet: &PixelPlanet,
        frames: u16,
        frame_delay_cs: u16,
        path: P,
    ) -> Result<()> {
        use std::fs::File;

        let frames = frames.max(1);
        let size = planet.output_size() as u16;
        let file = File::create(path.as_ref())
            .with_context(|| format!("failed to create {}", path.as_ref().display()))?;
        let mut encoder = gif::Encoder::new(file, size, size, &[])?;
        encoder.set_repeat(gif::Repeat::Infinite)?;

        for frame_index in 0..frames {
            let mut frame_planet = planet.clone();
            let denom = frames.saturating_sub(1).max(1) as f32;
            frame_planet.set_time(frame_index as f32 / denom);
            let image = frame_planet.render();
            let mut rgba = image.rgba_bytes();
            let mut frame = gif::Frame::from_rgba_speed(size, size, &mut rgba, 10);
            frame.delay = frame_delay_cs;
            encoder.write_frame(&frame)?;
        }

        Ok(())
    }
}

pub fn texture_from_image(image: &ImageData) -> Texture2D {
    let rgba = image.rgba_bytes();
    let texture = Texture2D::from_rgba8(image.width as u16, image.height as u16, &rgba);
    texture.set_filter(FilterMode::Nearest);
    texture
}

pub fn save_png<P: AsRef<Path>>(image: &ImageData, path: P) -> Result<()> {
    image::save_buffer_with_format(
        path.as_ref(),
        &image.rgba_bytes(),
        image.width,
        image.height,
        image::ColorType::Rgba8,
        image::ImageFormat::Png,
    )
    .with_context(|| format!("failed to save PNG to {}", path.as_ref().display()))
}

fn blit(source: &ImageData, target: &mut [u8], target_width: u32, dst_x: u32, dst_y: u32) {
    let source_bytes = source.rgba_bytes();
    for y in 0..source.height {
        let src_start = (y * source.width * 4) as usize;
        let src_end = src_start + (source.width * 4) as usize;
        let dst_start = (((dst_y + y) * target_width + dst_x) * 4) as usize;
        let dst_end = dst_start + (source.width * 4) as usize;
        target[dst_start..dst_end].copy_from_slice(&source_bytes[src_start..src_end]);
    }
}

fn hash01(mut value: u64) -> f32 {
    value ^= value >> 30;
    value = value.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value ^= value >> 27;
    value = value.wrapping_mul(0x94D0_49BB_1331_11EB);
    ((value ^ (value >> 31)) as f64 / u64::MAX as f64) as f32
}
