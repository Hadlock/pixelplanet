use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::fmt;

pub const MIN_PIXELS: u32 = 12;
pub const MAX_PIXELS: u32 = 5000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlanetType {
    TerranWet,
    TerranDry,
    Islands,
    NoAtmosphere,
    GasGiant1,
    GasGiant2,
    IceWorld,
    LavaWorld,
    Asteroid,
    BlackHole,
    Galaxy,
    Star,
}

impl PlanetType {
    pub const ALL: [Self; 12] = [
        Self::TerranWet,
        Self::TerranDry,
        Self::Islands,
        Self::NoAtmosphere,
        Self::GasGiant1,
        Self::GasGiant2,
        Self::IceWorld,
        Self::LavaWorld,
        Self::Asteroid,
        Self::BlackHole,
        Self::Galaxy,
        Self::Star,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            Self::TerranWet => "Terran Wet",
            Self::TerranDry => "Terran Dry",
            Self::Islands => "Islands",
            Self::NoAtmosphere => "No atmosphere",
            Self::GasGiant1 => "Gas giant 1",
            Self::GasGiant2 => "Gas giant 2",
            Self::IceWorld => "Ice World",
            Self::LavaWorld => "Lava World",
            Self::Asteroid => "Asteroid",
            Self::BlackHole => "Black Hole",
            Self::Galaxy => "Galaxy",
            Self::Star => "Star",
        }
    }

    pub fn relative_scale(self) -> f32 {
        match self {
            Self::BlackHole | Self::Star => 2.0,
            Self::GasGiant2 => 3.0,
            _ => 1.0,
        }
    }

    pub fn next(self) -> Self {
        let index = Self::ALL.iter().position(|item| *item == self).unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    pub fn previous(self) -> Self {
        let index = Self::ALL.iter().position(|item| *item == self).unwrap_or(0);
        Self::ALL[(index + Self::ALL.len() - 1) % Self::ALL.len()]
    }
}

impl fmt::Display for PlanetType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const TRANSPARENT: Self = Self::new(0, 0, 0, 0);
    pub const WHITE: Self = Self::new(255, 255, 255, 255);

    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_hex(input: &str) -> Option<Self> {
        let hex = input.trim().trim_start_matches('#');
        if hex.len() != 6 && hex.len() != 8 {
            return None;
        }
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        let a = if hex.len() == 8 {
            u8::from_str_radix(&hex[6..8], 16).ok()?
        } else {
            255
        };
        Some(Self::new(r, g, b, a))
    }

    pub fn to_hex_rgb(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    pub fn shade(self, factor: f32) -> Self {
        let f = factor.max(0.0);
        Self::new(
            ((self.r as f32 * f).min(255.0)) as u8,
            ((self.g as f32 * f).min(255.0)) as u8,
            ((self.b as f32 * f).min(255.0)) as u8,
            self.a,
        )
    }

    pub fn blend_over(self, bottom: Self) -> Self {
        let a = self.a as f32 / 255.0;
        let inv = 1.0 - a;
        Self::new(
            (self.r as f32 * a + bottom.r as f32 * inv) as u8,
            (self.g as f32 * a + bottom.g as f32 * inv) as u8,
            (self.b as f32 * a + bottom.b as f32 * inv) as u8,
            ((a + bottom.a as f32 / 255.0 * inv) * 255.0) as u8,
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Palette {
    colors: Vec<Rgba>,
}

impl Palette {
    pub fn new(colors: Vec<Rgba>) -> Self {
        Self { colors }
    }

    pub fn colors(&self) -> &[Rgba] {
        &self.colors
    }

    pub fn colors_mut(&mut self) -> &mut [Rgba] {
        &mut self.colors
    }

    pub fn set_color(&mut self, index: usize, color: Rgba) {
        if let Some(slot) = self.colors.get_mut(index) {
            *slot = color;
        }
    }

    pub fn sample(&self, t: f32) -> Rgba {
        if self.colors.is_empty() {
            return Rgba::WHITE;
        }
        let index = (t.clamp(0.0, 0.999) * self.colors.len() as f32) as usize;
        self.colors[index.min(self.colors.len() - 1)]
    }

    pub fn to_hex_lines(&self) -> String {
        self.colors
            .iter()
            .map(|color| color.to_hex_rgb())
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn parse_hex_list(input: &str, expected_len: usize) -> Self {
        let mut colors = input
            .replace(',', "\n")
            .lines()
            .filter_map(Rgba::from_hex)
            .collect::<Vec<_>>();
        colors.resize(expected_len, Rgba::TRANSPARENT);
        colors.truncate(expected_len);
        Self::new(colors)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Layer {
    pub name: String,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanetConfig {
    pub seed: u64,
    pub pixels: u32,
    pub rotation: f32,
    pub light: [f32; 2],
    pub dither: bool,
    pub time: f32,
}

impl Default for PlanetConfig {
    fn default() -> Self {
        Self {
            seed: 2_660_251_444,
            pixels: 100,
            rotation: 0.0,
            light: [0.39, 0.39],
            dither: true,
            time: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PixelPlanet {
    planet_type: PlanetType,
    config: PlanetConfig,
    palette: Palette,
    original_palette: Palette,
    layers: Vec<Layer>,
    // Computed in set_seed / new to match Godot's set_seed randf_range for cloud_cover etc.
    #[serde(default)]
    cloud_cover: f32,
}

impl PixelPlanet {
    pub fn new(planet_type: PlanetType, mut config: PlanetConfig) -> Self {
        config.pixels = config.pixels.clamp(MIN_PIXELS, MAX_PIXELS);
        // match original tscn light_origin defaults for gas types
        match planet_type {
            PlanetType::GasGiant1 => config.light = [0.25, 0.25],
            PlanetType::GasGiant2 => config.light = [-0.1, 0.3],
            _ => {}
        }
        // set initial rotation from tscn material defaults for canonical "fresh" look
        match planet_type {
            PlanetType::TerranWet | PlanetType::Islands => config.rotation = 0.2,
            _ => {}
        }
        let palette = default_palette(planet_type);
        let mut this = Self {
            planet_type,
            config,
            original_palette: palette.clone(),
            palette,
            layers: default_layers(planet_type),
            cloud_cover: 0.5,
        };
        this.apply_seed_randoms();
        this
    }

    pub fn planet_type(&self) -> PlanetType {
        self.planet_type
    }

    pub fn set_planet_type(&mut self, planet_type: PlanetType) {
        let seed = self.config.seed;
        let pixels = self.config.pixels;
        let rotation = self.config.rotation;
        let mut light = self.config.light;
        let dither = self.config.dither;
        let time = self.config.time;
        // match original scene default light_origins for canonical look on type switch
        match planet_type {
            PlanetType::GasGiant1 => light = [0.25, 0.25],
            PlanetType::GasGiant2 => light = [-0.1, 0.3],
            _ => {}
        }
        *self = Self::new(
            planet_type,
            PlanetConfig {
                seed,
                pixels,
                rotation,
                light,
                dither,
                time,
            },
        );
    }

    pub fn config(&self) -> &PlanetConfig {
        &self.config
    }

    pub fn palette(&self) -> &Palette {
        &self.palette
    }

    pub fn palette_mut(&mut self) -> &mut Palette {
        &mut self.palette
    }

    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    pub fn relative_scale(&self) -> f32 {
        self.planet_type.relative_scale()
    }

    pub fn output_size(&self) -> u32 {
        ((self.config.pixels as f32 * self.relative_scale()).round() as u32).max(1)
    }

    pub fn set_seed(&mut self, seed: u64) {
        self.config.seed = seed;
        self.apply_seed_randoms();
    }

    pub fn randomize_seed(&mut self) {
        self.config.seed = rand::thread_rng().gen();
    }

    pub fn set_pixels(&mut self, pixels: u32) {
        self.config.pixels = pixels.clamp(MIN_PIXELS, MAX_PIXELS);
    }

    pub fn set_rotation(&mut self, rotation: f32) {
        self.config.rotation = rotation.rem_euclid(std::f32::consts::TAU);
    }

    pub fn set_light(&mut self, light: [f32; 2]) {
        self.config.light = [light[0].clamp(0.0, 1.0), light[1].clamp(0.0, 1.0)];
    }

    pub fn set_dither(&mut self, dither: bool) {
        self.config.dither = dither;
    }

    pub fn set_time(&mut self, time: f32) {
        self.config.time = time;
    }

    pub fn toggle_layer(&mut self, index: usize) {
        if let Some(layer) = self.layers.get_mut(index) {
            layer.visible = !layer.visible;
        }
    }

    pub fn reset_palette(&mut self) {
        self.palette = self.original_palette.clone();
    }

    pub fn set_palette_from_hex(&mut self, input: &str) {
        self.palette = Palette::parse_hex_list(input, self.palette.colors.len());
    }

    fn apply_seed_randoms(&mut self) {
        let sd = self.config.seed;
        match self.planet_type {
            PlanetType::TerranWet | PlanetType::Islands => {
                // Rivers.gd / LandMasses.gd : randf_range(0.35, 0.6) after seed(sd)
                self.cloud_cover = godot_randf_range(sd, 0.35, 0.6);
            }
            PlanetType::GasGiant1 => {
                // GasPlanet.gd : randf_range(0.28, 0.5) for Cloud2
                self.cloud_cover = godot_randf_range(sd, 0.28, 0.5);
            }
            _ => {
                // default not used, or tscn initial for others that don't override in set_seed
                self.cloud_cover = match self.planet_type {
                    PlanetType::TerranWet => 0.47,
                    PlanetType::Islands => 0.415,
                    PlanetType::IceWorld => 0.546,
                    _ => 0.5,
                };
            }
        }
    }

    pub fn randomize_palette(&mut self) {
        let mut rng = ChaCha8Rng::seed_from_u64(self.config.seed ^ 0x9E37_79B9);
        let count = self.palette.colors.len().max(3);
        let hue_diff = rng.gen_range(0.35..1.1);
        let saturation = rng.gen_range(0.35..0.85);
        let phase = [
            rng.gen_range(0.0..1.0),
            rng.gen_range(0.0..1.0),
            rng.gen_range(0.0..1.0),
        ];
        let mut colors = Vec::with_capacity(count);
        for i in 0..count {
            let t = i as f32 / (count.saturating_sub(1).max(1)) as f32;
            let color = |p: f32| {
                ((0.5 + 0.5 * saturation * (std::f32::consts::TAU * (hue_diff * t + p)).cos())
                    * 255.0) as u8
            };
            colors.push(Rgba::new(
                color(phase[0]),
                color(phase[1]),
                color(phase[2]),
                255,
            ));
        }
        self.palette = Palette::new(colors);
    }

    pub fn render(&self) -> ImageData {
        generate(self)
    }
}

#[derive(Debug, Clone)]
pub struct ImageData {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Rgba>,
}

impl ImageData {
    pub fn rgba_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.pixels.len() * 4);
        for color in &self.pixels {
            out.extend_from_slice(&[color.r, color.g, color.b, color.a]);
        }
        out
    }
}

fn default_layers(planet_type: PlanetType) -> Vec<Layer> {
    let names: &[&str] = match planet_type {
        PlanetType::TerranWet => &["Land", "Cloud"],
        PlanetType::TerranDry => &["Land"],
        PlanetType::Islands => &["Water", "Land", "Cloud"],
        PlanetType::NoAtmosphere => &["Ground", "Craters"],
        PlanetType::GasGiant1 => &["Cloud", "Cloud2"],
        PlanetType::GasGiant2 => &["GasLayers", "Ring"],
        PlanetType::IceWorld => &["Land", "Lakes", "Clouds"],
        PlanetType::LavaWorld => &["Land", "Craters", "LavaRivers"],
        PlanetType::Asteroid => &["Asteroid"],
        PlanetType::BlackHole => &["BlackHole", "Disk"],
        PlanetType::Galaxy => &["Galaxy"],
        PlanetType::Star => &["Blobs", "Star", "StarFlares"],
    };
    names
        .iter()
        .map(|name| Layer {
            name: (*name).to_owned(),
            visible: true,
        })
        .collect()
}

fn default_palette(planet_type: PlanetType) -> Palette {
    let hexes: &[&str] = match planet_type {
        PlanetType::TerranWet => &[
            "#63AB3F", "#3B7D4F", "#2F5753", "#283540", "#4FA4B8", "#404973", "#F5FFE8", "#DFE0E8",
            "#686F99", "#404973",
        ],
        PlanetType::TerranDry => &["#FF8933", "#E64539", "#AD2F45", "#52333F", "#3D2936"],
        PlanetType::Islands => &[
            "#92E8C0", "#4FA4B8", "#2C354D", "#C8D45D", "#63AB3F", "#2F5753", "#283540", "#DFE0E8",
            "#A3A7C2", "#686F99", "#404973",
        ],
        PlanetType::NoAtmosphere => &["#A3A7C2", "#4C6885", "#3A3F5E", "#4C6885", "#3A3F5E"],
        PlanetType::Asteroid => &["#A3A7C2", "#4C6885", "#3A3F5E"],
        PlanetType::GasGiant1 => &[
            "#3B2027", "#3B2027", "#000000", "#211818",
            "#F0B541", "#CF752B", "#AB5130", "#7D3833",
        ],
        PlanetType::GasGiant2 => &[
            "#EEC39A", "#D9A066", "#8F563B",
            "#663A31", "#45283C", "#222034",
        ],
        PlanetType::IceWorld => &[
            "#FAFFFF", "#C7D4E1", "#928FB8", "#4FA4B8", "#4C6885", "#3A3F5E", "#E1F2FF", "#C0E3FF",
            "#5E70A5", "#404973",
        ],
        PlanetType::LavaWorld => &[
            "#8F4D57", "#52333F", "#3D2936", "#52333F", "#3D2936", "#FF8933", "#E64539",
            "#AD2F45",
        ],
        PlanetType::BlackHole => &[
            "#020207", "#24113A", "#5A2B6F", "#C96058", "#FFD27B", "#FFFFFF",
        ],
        PlanetType::Galaxy => &[
            "#030312", "#111B35", "#253E69", "#8D4B8F", "#E07472", "#FFDDA1", "#FFFFFF",
        ],
        PlanetType::Star => &["#4B110D", "#A72B18", "#EF7138", "#FFD56C", "#FFFFFF"],
    };
    Palette::new(hexes.iter().filter_map(|hex| Rgba::from_hex(hex)).collect())
}

fn generate(planet: &PixelPlanet) -> ImageData {
    let size = planet.output_size();
    let mut pixels = vec![Rgba::TRANSPARENT; (size * size) as usize];
    let cfg = planet.config();
    let mut ctx = RenderCtx {
        seed: cfg.seed,
        pixels: cfg.pixels as f32,
        rotation: cfg.rotation,
        time: cfg.time,
        light: cfg.light,
        dither: cfg.dither,
        palette: planet.palette(),
    };

    for y in 0..size {
        for x in 0..size {
            let uv = [
                (x as f32 + 0.5) / size as f32,
                (y as f32 + 0.5) / size as f32,
            ];
            let color = match planet.planet_type {
                PlanetType::BlackHole => black_hole(&ctx, uv, planet),
                PlanetType::Galaxy => galaxy(&ctx, uv, planet),
                PlanetType::Star => star(&ctx, uv, planet),
                PlanetType::GasGiant1 | PlanetType::GasGiant2 => gas_giant(&ctx, uv, planet),
                _ => rocky_planet(&mut ctx, uv, planet),
            };
            pixels[(y * size + x) as usize] = color;
        }
    }

    ImageData {
        width: size,
        height: size,
        pixels,
    }
}

#[derive(Clone, Copy)]
struct RenderCtx<'a> {
    seed: u64,
    pixels: f32,
    rotation: f32,
    time: f32,
    light: [f32; 2],
    dither: bool,
    palette: &'a Palette,
}

impl RenderCtx<'_> {
    fn config_dither(self) -> bool {
        self.dither
    }
}

fn rocky_planet(ctx: &mut RenderCtx<'_>, uv: [f32; 2], planet: &PixelPlanet) -> Rgba {
    match planet.planet_type {
        PlanetType::TerranWet => return terran_wet_pixel(ctx, uv, planet),
        PlanetType::TerranDry => return dry_terran_pixel(ctx, uv, planet),
        PlanetType::Islands => return islands_pixel(ctx, uv, planet),
        PlanetType::IceWorld => return ice_world_pixel(ctx, uv, planet),
        PlanetType::NoAtmosphere => return no_atmosphere_pixel(ctx, uv, planet),
        PlanetType::LavaWorld => return lava_world_pixel(ctx, uv, planet),
        PlanetType::Asteroid => return asteroid_pixel(ctx, uv, planet),
        _ => {}
    }

    let p = centered(uv);
    let dist = len(p);
    let radius = match planet.planet_type {
        PlanetType::Asteroid => 0.44 + noise(ctx.seed, p[0] * 7.0, p[1] * 7.0) * 0.06,
        _ => 0.48,
    };
    if dist > radius {
        return Rgba::TRANSPARENT;
    }

    let sphere = spherify(rotate(uv, ctx.rotation + ctx.time * 0.1));
    let n = fbm(ctx.seed, sphere[0] * 5.0, sphere[1] * 5.0, 5);
    let n2 = fbm(ctx.seed ^ 44, sphere[0] * 11.0, sphere[1] * 11.0, 4);
    let light = light_amount(ctx, uv, dist / radius);

    match planet.planet_type {
        PlanetType::LavaWorld => lava_world(ctx, n, n2, light, planet),
        PlanetType::NoAtmosphere | PlanetType::Asteroid => {
            crater_world(ctx, sphere, n, light, planet)
        }
        _ => terrain_color(ctx, n * light, 0, ctx.palette.colors().len()),
    }
}

fn lava_world(ctx: &RenderCtx<'_>, n: f32, n2: f32, light: f32, planet: &PixelPlanet) -> Rgba {
    let mut color = terrain_color(ctx, (n * 0.6 + 0.1) * light, 0, 3);
    if layer_visible(planet, 2) && n2 > 0.58 {
        color = terrain_color(ctx, (n2 * 1.2).min(1.0), 3, 3).shade(light.max(0.75));
    }
    color
}

fn crater_world(
    ctx: &RenderCtx<'_>,
    sphere: [f32; 2],
    n: f32,
    light: f32,
    planet: &PixelPlanet,
) -> Rgba {
    let mut value = n * light;
    if layer_visible(planet, 1) {
        let craters = fbm(ctx.seed ^ 99, sphere[0] * 18.0, sphere[1] * 18.0, 3);
        if craters > 0.72 {
            value *= 0.55;
        }
    }
    terrain_color(ctx, value, 0, ctx.palette.colors().len())
}

fn terran_wet_pixel(ctx: &RenderCtx<'_>, uv: [f32; 2], planet: &PixelPlanet) -> Rgba {
    let mut color = if layer_visible(planet, 0) {
        land_rivers_shader(
            ctx,
            uv,
            &planet.palette.colors()[0..6],
            4.6,
            6,
            0.287,
            0.476,
            0.368,
        )
    } else {
        Rgba::TRANSPARENT
    };
    if layer_visible(planet, 1) {
        color = cloud_shader(
            ctx,
            uv,
            &planet.palette.colors()[6..10],
            7.315,
            2,
            planet.cloud_cover,
            2.0,
            0.52,
            0.62,
            0.14,
        )
        .blend_over(color);
    }
    color
}

fn islands_pixel(ctx: &RenderCtx<'_>, uv: [f32; 2], planet: &PixelPlanet) -> Rgba {
    let mut color = if layer_visible(planet, 0) {
        planet_under_shader(ctx, uv, &planet.palette.colors()[0..3], 5.228, 3, 0.4, 0.6, 0.2)
    } else {
        Rgba::TRANSPARENT
    };
    if layer_visible(planet, 1) {
        color = planet_landmass_shader(
            ctx,
            uv,
            &planet.palette.colors()[3..7],
            4.292,
            6,
            0.32,
            0.534,
            0.633,
            0.16,
        )
        .blend_over(color);
    }
    if layer_visible(planet, 2) {
        color = cloud_shader(
            ctx,
            uv,
            &planet.palette.colors()[7..11],
            7.745,
            2,
            planet.cloud_cover,
            2.0,
            0.52,
            0.62,
            0.16,
        )
        .blend_over(color);
    }
    color
}

fn ice_world_pixel(ctx: &RenderCtx<'_>, uv: [f32; 2], planet: &PixelPlanet) -> Rgba {
    let ice_ctx = RenderCtx {
        light: [0.3, 0.3],
        ..*ctx
    };
    let mut color = if layer_visible(planet, 0) {
        planet_under_shader(
            &ice_ctx,
            uv,
            &planet.palette.colors()[0..3],
            8.0,
            2,
            0.48,
            0.632,
            0.32,
        )
    } else {
        Rgba::TRANSPARENT
    };
    if layer_visible(planet, 1) {
        color = lake_shader(
            &ice_ctx,
            uv,
            &planet.palette.colors()[3..6],
            10.0,
            3,
            0.024,
            0.047,
            0.55,
            0.4,
        )
        .blend_over(color);
    }
    if layer_visible(planet, 2) {
        color = cloud_shader(
            &ice_ctx,
            uv,
            &planet.palette.colors()[6..10],
            4.0,
            4,
            planet.cloud_cover,
            2.5,
            0.566,
            0.781,
            0.08,
        )
        .blend_over(color);
    }
    color
}

fn dry_terran_pixel(ctx: &RenderCtx<'_>, uv_real: [f32; 2], planet: &PixelPlanet) -> Rgba {
    if !layer_visible(planet, 0) {
        return Rgba::TRANSPARENT;
    }

    let pixels = ctx.pixels;
    let uv_pixel = pixelize(uv_real, pixels);
    let dith = dither_shader(uv_pixel, uv_real, pixels);
    let d_circle = distance(uv_pixel, [0.5, 0.5]);
    let a = step(d_circle, 0.49999);
    if a == 0.0 {
        return Rgba::TRANSPARENT;
    }

    let mut uv = spherify(uv_pixel);
    let mut d_light = distance(uv, ctx.light);
    uv = rotate(uv, ctx.rotation);

    let seed = shader_seed(ctx);
    let f = shader_fbm(
        uv_add(uv_mul(uv, 8.0), [ctx.time * 0.32, 0.0]),
        seed,
        8.0,
        3,
        [2.0, 1.0],
    );

    d_light = smoothstep(-0.3, 1.2, d_light);
    if d_light < 0.362 {
        d_light *= 0.9;
    }
    if d_light < 0.525 {
        d_light *= 0.9;
    }

    let mut c = d_light * f.powf(0.8) * 3.5;
    if dith || !ctx.config_dither() {
        c += 0.02;
        c *= 1.05;
    }

    let posterize = (c * 4.0).floor() / 4.0;
    let colors = planet.palette.colors();
    let index = (posterize.min(1.0) * (colors.len().saturating_sub(1)) as f32) as usize;
    colors[index.min(colors.len().saturating_sub(1))]
}

fn no_atmosphere_pixel(ctx: &RenderCtx<'_>, uv: [f32; 2], planet: &PixelPlanet) -> Rgba {
    let mut color = if layer_visible(planet, 0) {
        no_atmosphere_ground_shader(ctx, uv, &planet.palette.colors()[0..3], 8.0, 4, 0.615, 0.729, 0.32)
    } else {
        Rgba::TRANSPARENT
    };
    if layer_visible(planet, 1) {
        color = crater_shader(ctx, uv, &planet.palette.colors()[3..5], 5.0, 0.465, 0.2)
            .blend_over(color);
    }
    color
}

fn lava_world_pixel(ctx: &RenderCtx<'_>, uv: [f32; 2], planet: &PixelPlanet) -> Rgba {
    let mut color = if layer_visible(planet, 0) {
        no_atmosphere_ground_shader(ctx, uv, &planet.palette.colors()[0..3], 10.0, 3, 0.4, 0.6, 0.4)
    } else {
        Rgba::TRANSPARENT
    };
    if layer_visible(planet, 1) {
        color = crater_shader(ctx, uv, &planet.palette.colors()[3..5], 3.5, 0.4, 0.16)
            .blend_over(color);
    }
    if layer_visible(planet, 2) {
        color = lava_rivers_shader(
            ctx,
            uv,
            &planet.palette.colors()[5..8],
            10.0,
            4,
            0.019,
            0.036,
            0.579,
        )
        .blend_over(color);
    }
    color
}

fn asteroid_pixel(ctx: &RenderCtx<'_>, uv_real: [f32; 2], planet: &PixelPlanet) -> Rgba {
    if !layer_visible(planet, 0) {
        return Rgba::TRANSPARENT;
    }

    let pixels = ctx.pixels;
    let mut uv = pixelize(uv_real, pixels);
    let dith = dither_shader(uv, uv_real, pixels);
    let d = distance(uv, [0.5, 0.5]);
    uv = rotate(uv, ctx.rotation);

    let seed = shader_seed(ctx);
    let n = shader_fbm_untiled(uv_mul(uv, 5.294), seed, 2);
    let n2 = shader_fbm_untiled(
        uv_add(
            uv_mul(uv, 5.294),
            uv_mul(uv_sub(rotate(ctx.light, ctx.rotation), [0.5, 0.5]), 0.5),
        ),
        seed,
        2,
    );
    let n_step = step(0.2, n - d);
    let n2_step = step(0.2, n2 - d);
    if n_step == 0.0 {
        return Rgba::TRANSPARENT;
    }

    let noise_rel = (n2_step + n2) - (n_step + n);
    let c1 = crater_value_raw(uv, seed, 5.294, 0.0, 0.0);
    let c2 = crater_value_raw(uv_add(uv, uv_mul(uv_sub(ctx.light, [0.5, 0.5]), 0.03)), seed, 5.294, 0.0, 0.0);

    let colors = planet.palette.colors();
    let mut col = colors[1.min(colors.len() - 1)];
    if noise_rel < -0.06 || (noise_rel < -0.04 && (dith || !ctx.config_dither())) {
        col = colors[0];
    }
    if noise_rel > 0.05 || (noise_rel > 0.03 && (dith || !ctx.config_dither())) {
        col = colors[2.min(colors.len() - 1)];
    }
    if c1 > 0.4 {
        col = colors[1.min(colors.len() - 1)];
    }
    if c2 < c1 {
        col = colors[2.min(colors.len() - 1)];
    }
    col
}

#[allow(clippy::too_many_arguments)]
fn no_atmosphere_ground_shader(
    ctx: &RenderCtx<'_>,
    uv_real: [f32; 2],
    colors: &[Rgba],
    size: f32,
    octaves: usize,
    light_border_1: f32,
    light_border_2: f32,
    time_coeff: f32,
) -> Rgba {
    let pixels = ctx.pixels;
    let mut uv = pixelize(uv_real, pixels);
    let d_circle = distance(uv, [0.5, 0.5]);
    let a = step(d_circle, 0.49999);
    if a == 0.0 {
        return Rgba::TRANSPARENT;
    }

    let mut d_light = distance(uv, ctx.light);
    let dith = dither_shader(uv, uv_real, pixels);
    uv = rotate(uv, ctx.rotation);
    let seed = shader_seed(ctx);
    let fbm1 = shader_fbm(uv, seed, size, octaves, [1.0, 1.0]);
    d_light += shader_fbm(
        uv_add(uv_add(uv_mul(uv, size), uv_splat(fbm1)), [ctx.time * time_coeff, 0.0]),
        seed,
        size,
        octaves,
        [1.0, 1.0],
    ) * 0.3;

    let dither_border = 2.0 / pixels;
    let mut col = colors[0];
    if d_light > light_border_1 {
        col = colors[1.min(colors.len() - 1)];
        if d_light < light_border_1 + dither_border && (dith || !ctx.config_dither()) {
            col = colors[0];
        }
    }
    if d_light > light_border_2 {
        col = colors[2.min(colors.len() - 1)];
        if d_light < light_border_2 + dither_border && (dith || !ctx.config_dither()) {
            col = colors[1.min(colors.len() - 1)];
        }
    }
    col
}

fn crater_shader(
    ctx: &RenderCtx<'_>,
    uv_real: [f32; 2],
    colors: &[Rgba],
    size: f32,
    light_border: f32,
    time_speed: f32,
) -> Rgba {
    let pixels = ctx.pixels;
    let mut uv = pixelize(uv_real, pixels);
    let d_circle = distance(uv, [0.5, 0.5]);
    let mut a = step(d_circle, 0.49999);
    if a == 0.0 {
        return Rgba::TRANSPARENT;
    }

    let d_light = distance(uv, ctx.light);
    uv = rotate(uv, ctx.rotation);
    uv = spherify(uv);
    let seed = shader_seed(ctx);
    let c1 = crater_value_tiled(uv, seed, size, ctx.time, time_speed);
    let c2 = crater_value_tiled(
        uv_add(uv, uv_mul(uv_sub(ctx.light, [0.5, 0.5]), 0.03)),
        seed,
        size,
        ctx.time,
        time_speed,
    );

    let mut col = colors[0];
    a *= step(0.5, c1);
    if c2 < c1 - (0.5 - d_light) * 2.0 {
        col = colors[1.min(colors.len() - 1)];
    }
    if d_light > light_border {
        col = colors[1.min(colors.len() - 1)];
    }
    a *= step(d_circle, 0.5);
    Rgba::new(col.r, col.g, col.b, (a * col.a as f32) as u8)
}

#[allow(clippy::too_many_arguments)]
fn lava_rivers_shader(
    ctx: &RenderCtx<'_>,
    uv_real: [f32; 2],
    colors: &[Rgba],
    size: f32,
    octaves: usize,
    light_border_1: f32,
    light_border_2: f32,
    river_cutoff: f32,
) -> Rgba {
    let pixels = ctx.pixels;
    let mut uv = pixelize(uv_real, pixels);
    let mut d_light = distance(uv, ctx.light);
    let d_circle = distance(uv, [0.5, 0.5]);
    let mut a = step(d_circle, 0.49999);
    if a == 0.0 {
        return Rgba::TRANSPARENT;
    }

    uv = rotate(uv, ctx.rotation);
    uv = spherify(uv);
    let seed = shader_seed(ctx);
    let fbm1 = shader_fbm(
        uv_add(uv_mul(uv, size), [ctx.time * 0.4, 0.0]),
        seed,
        size,
        octaves,
        [2.0, 1.0],
    );
    let mut river_fbm = shader_fbm(
        uv_add(uv, uv_splat(fbm1 * 2.5)),
        seed,
        size,
        octaves,
        [2.0, 1.0],
    );
    d_light = d_light.powf(2.0) * 0.4;
    d_light -= d_light * river_fbm;
    river_fbm = step(river_cutoff, river_fbm);

    let mut col = colors[0];
    if d_light > light_border_1 {
        col = colors[1.min(colors.len() - 1)];
    }
    if d_light > light_border_2 {
        col = colors[2.min(colors.len() - 1)];
    }
    a *= step(river_cutoff, river_fbm);
    Rgba::new(col.r, col.g, col.b, (a * col.a as f32) as u8)
}

#[allow(clippy::too_many_arguments)]
fn planet_under_shader(
    ctx: &RenderCtx<'_>,
    uv_real: [f32; 2],
    colors: &[Rgba],
    size: f32,
    octaves: usize,
    light_border_1: f32,
    light_border_2: f32,
    time_coeff: f32,
) -> Rgba {
    let pixels = ctx.pixels;
    let uv_pixel = pixelize(uv_real, pixels);
    let a = step(distance(uv_pixel, [0.5, 0.5]), 0.49999);
    if a == 0.0 {
        return Rgba::TRANSPARENT;
    }
    let dith = dither_shader(uv_pixel, uv_real, pixels);
    let mut uv = spherify(uv_pixel);
    uv = rotate(uv, ctx.rotation);
    let seed = shader_seed(ctx);
    let mut d_light = distance(uv_pixel, ctx.light);
    d_light += shader_fbm(
        uv_add(uv_mul(uv, size), [ctx.time * time_coeff, 0.0]),
        seed,
        size,
        octaves,
        [2.0, 1.0],
    ) * 0.3;
    let dither_border = 2.0 / pixels;
    let mut col = colors[0];
    if d_light > light_border_1 {
        col = colors[1.min(colors.len() - 1)];
        if d_light < light_border_1 + dither_border && (dith || !ctx.config_dither()) {
            col = colors[0];
        }
    }
    if d_light > light_border_2 {
        col = colors[2.min(colors.len() - 1)];
        if d_light < light_border_2 + dither_border && (dith || !ctx.config_dither()) {
            col = colors[1.min(colors.len() - 1)];
        }
    }
    col
}

#[allow(clippy::too_many_arguments)]
fn planet_landmass_shader(
    ctx: &RenderCtx<'_>,
    uv_real: [f32; 2],
    colors: &[Rgba],
    size: f32,
    octaves: usize,
    light_border_1: f32,
    light_border_2: f32,
    land_cutoff: f32,
    time_coeff: f32,
) -> Rgba {
    let pixels = ctx.pixels;
    let uv_pixel = pixelize(uv_real, pixels);
    if step(distance(uv_pixel, [0.5, 0.5]), 0.49999) == 0.0 {
        return Rgba::TRANSPARENT;
    }
    let mut uv = rotate(uv_pixel, ctx.rotation);
    uv = spherify(uv);
    let base = uv_add(uv_mul(uv, size), [ctx.time * time_coeff, 0.0]);
    let seed = shader_seed(ctx);
    let fbm1 = shader_fbm(base, seed, size, octaves, [2.0, 1.0]);
    if fbm1 < land_cutoff {
        return Rgba::TRANSPARENT;
    }
    let mut fbm2 = shader_fbm(
        uv_sub(base, uv_mul(ctx.light, fbm1)),
        seed,
        size,
        octaves,
        [2.0, 1.0],
    );
    let mut fbm3 = shader_fbm(
        uv_sub(base, uv_mul(ctx.light, 1.5 * fbm1)),
        seed,
        size,
        octaves,
        [2.0, 1.0],
    );
    let mut fbm4 = shader_fbm(
        uv_sub(base, uv_mul(ctx.light, 2.0 * fbm1)),
        seed,
        size,
        octaves,
        [2.0, 1.0],
    );
    let mut d_light = distance(uv_pixel, ctx.light);
    if d_light < light_border_1 {
        fbm4 *= 0.9;
    }
    if d_light > light_border_1 {
        fbm2 *= 1.05;
        fbm3 *= 1.05;
        fbm4 *= 1.05;
    }
    if d_light > light_border_2 {
        fbm2 *= 1.3;
        fbm3 *= 1.4;
        fbm4 *= 1.8;
    }
    d_light = d_light.powf(2.0) * 0.1;
    let mut col = colors[3.min(colors.len() - 1)];
    if fbm4 + d_light < fbm1 {
        col = colors[2.min(colors.len() - 1)];
    }
    if fbm3 + d_light < fbm1 {
        col = colors[1.min(colors.len() - 1)];
    }
    if fbm2 + d_light < fbm1 {
        col = colors[0];
    }
    col
}

#[allow(clippy::too_many_arguments)]
fn land_rivers_shader(
    ctx: &RenderCtx<'_>,
    uv_real: [f32; 2],
    colors: &[Rgba],
    size: f32,
    octaves: usize,
    light_border_1: f32,
    light_border_2: f32,
    river_cutoff: f32,
) -> Rgba {
    let pixels = ctx.pixels;
    let uv_pixel = pixelize(uv_real, pixels);
    if step(distance(uv_pixel, [0.5, 0.5]), 0.49999) == 0.0 {
        return Rgba::TRANSPARENT;
    }
    let dith = dither_shader(uv_pixel, uv_real, pixels);
    let mut uv = spherify(uv_pixel);
    let mut d_light = distance(uv, ctx.light);
    uv = rotate(uv, ctx.rotation);
    let base = uv_add(uv_mul(uv, size), [ctx.time * 0.2, 0.0]);
    let seed = shader_seed(ctx);
    let fbm1 = shader_fbm(base, seed, size, octaves, [2.0, 1.0]);
    let mut fbm2 = shader_fbm(
        uv_sub(base, uv_mul(ctx.light, fbm1)),
        seed,
        size,
        octaves,
        [2.0, 1.0],
    );
    let mut fbm3 = shader_fbm(
        uv_sub(base, uv_mul(ctx.light, 1.5 * fbm1)),
        seed,
        size,
        octaves,
        [2.0, 1.0],
    );
    let mut fbm4 = shader_fbm(
        uv_sub(base, uv_mul(ctx.light, 2.0 * fbm1)),
        seed,
        size,
        octaves,
        [2.0, 1.0],
    );
    let river_fbm = step(
        river_cutoff,
        shader_fbm(
            uv_add(base, uv_splat(fbm1 * 6.0)),
            seed,
            size,
            octaves,
            [2.0, 1.0],
        ),
    );
    let dither_border = 3.951 / pixels;
    if d_light < light_border_1 {
        fbm4 *= 0.9;
    }
    if d_light > light_border_1 {
        fbm2 *= 1.05;
        fbm3 *= 1.05;
        fbm4 *= 1.05;
    }
    if d_light > light_border_2 {
        fbm2 *= 1.3;
        fbm3 *= 1.4;
        fbm4 *= 1.8;
        if d_light < light_border_2 + dither_border && (dith || !ctx.config_dither()) {
            fbm4 *= 0.5;
        }
    }
    d_light = d_light.powf(2.0) * 0.4;
    let mut col = colors[3.min(colors.len() - 1)];
    if fbm4 + d_light < fbm1 * 1.5 {
        col = colors[2.min(colors.len() - 1)];
    }
    if fbm3 + d_light < fbm1 {
        col = colors[1.min(colors.len() - 1)];
    }
    if fbm2 + d_light < fbm1 {
        col = colors[0];
    }
    if river_fbm < fbm1 * 0.5 {
        col = colors[5.min(colors.len() - 1)];
        if fbm4 + d_light < fbm1 * 1.5 {
            col = colors[4.min(colors.len() - 1)];
        }
    }
    col
}

#[allow(clippy::too_many_arguments)]
fn lake_shader(
    ctx: &RenderCtx<'_>,
    uv_real: [f32; 2],
    colors: &[Rgba],
    size: f32,
    octaves: usize,
    light_border_1: f32,
    light_border_2: f32,
    cutoff: f32,
    time_coeff: f32,
) -> Rgba {
    let mut col = planet_landmass_shader(
        ctx,
        uv_real,
        colors,
        size,
        octaves,
        light_border_1,
        light_border_2,
        cutoff,
        time_coeff,
    );
    if col.a > 0 {
        col.a = 210;
    }
    col
}

#[allow(clippy::too_many_arguments)]
fn cloud_shader(
    ctx: &RenderCtx<'_>,
    uv_real: [f32; 2],
    colors: &[Rgba],
    size: f32,
    octaves: usize,
    cloud_cover: f32,
    stretch: f32,
    light_border_1: f32,
    light_border_2: f32,
    time_coeff: f32,
) -> Rgba {
    let pixels = ctx.pixels;
    let uv_pixel = pixelize(uv_real, pixels);
    let a = step(distance(uv_pixel, [0.5, 0.5]), 0.49999);
    let d_center = distance(uv_pixel, [0.5, 0.5]);
    if a == 0.0 {
        return Rgba::TRANSPARENT;
    }
    let d_light = distance(uv_pixel, ctx.light);
    let mut uv = rotate(uv_pixel, ctx.rotation);
    uv = spherify(uv);
    uv[1] += smoothstep(0.0, 1.3, (uv[0] - 0.4).abs());
    let c = cloud_alpha_shader(ctx, [uv[0], uv[1] * stretch], size, octaves, time_coeff);
    let mut col = colors[0];
    if c < cloud_cover + 0.03 {
        col = colors[1.min(colors.len() - 1)];
    }
    if d_light + c * 0.2 > light_border_1 {
        col = colors[2.min(colors.len() - 1)];
    }
    if d_light + c * 0.2 > light_border_2 {
        col = colors[3.min(colors.len() - 1)];
    }
    let alpha = step(cloud_cover, c) * step(d_center, 0.5) * a;
    Rgba::new(col.r, col.g, col.b, (alpha * col.a as f32) as u8)
}

fn pixelize(uv: [f32; 2], pixels: f32) -> [f32; 2] {
    [
        (uv[0] * pixels).floor() / pixels,
        (uv[1] * pixels).floor() / pixels,
    ]
}

fn shader_seed(ctx: &RenderCtx<'_>) -> f32 {
    (ctx.seed % 1000) as f32 / 100.0
}

fn shader_fbm(coord: [f32; 2], seed: f32, size: f32, octaves: usize, tile: [f32; 2]) -> f32 {
    let mut value = 0.0;
    let mut scale = 0.5;
    let mut c = coord;
    for _ in 0..octaves {
        value += shader_noise(c, seed, size, tile) * scale;
        c = uv_mul(c, 2.0);
        scale *= 0.5;
    }
    value
}

fn shader_noise(coord: [f32; 2], seed: f32, size: f32, tile: [f32; 2]) -> f32 {
    let i = [coord[0].floor(), coord[1].floor()];
    let f = [fract(coord[0]), fract(coord[1])];
    let a = shader_rand(i, seed, size, tile);
    let b = shader_rand([i[0] + 1.0, i[1]], seed, size, tile);
    let c = shader_rand([i[0], i[1] + 1.0], seed, size, tile);
    let d = shader_rand([i[0] + 1.0, i[1] + 1.0], seed, size, tile);
    let cubic = [
        f[0] * f[0] * (3.0 - 2.0 * f[0]),
        f[1] * f[1] * (3.0 - 2.0 * f[1]),
    ];
    mix(a, b, cubic[0]) + (c - a) * cubic[1] * (1.0 - cubic[0]) + (d - b) * cubic[0] * cubic[1]
}

fn shader_rand(coord: [f32; 2], seed: f32, size: f32, tile: [f32; 2]) -> f32 {
    let tile_size = [tile[0] * size.round(), tile[1] * size.round()];
    let c = [
        positive_mod(coord[0], tile_size[0].max(1.0)),
        positive_mod(coord[1], tile_size[1].max(1.0)),
    ];
    fract((c[0] * 12.9898 + c[1] * 78.233).sin() * 15.5453 * seed)
}

fn shader_rand_untiled(coord: [f32; 2], seed: f32) -> f32 {
    fract((coord[0] * 12.9898 + coord[1] * 78.233).sin() * 15.5453 * seed)
}

fn cloud_alpha_shader(ctx: &RenderCtx<'_>, uv: [f32; 2], size: f32, octaves: usize, time_coeff: f32) -> f32 {
    let seed = shader_seed(ctx);
    let mut c_noise = 0.0;
    for i in 0..9 {
        let offset = (i + 1) as f32 + 10.0;
        c_noise += circle_noise_shader(
            uv_add(
                uv_add(uv_mul(uv_mul(uv, size), 0.3), [offset, offset]),
                [ctx.time * time_coeff, 0.0],
            ),
            seed,
            size,
        );
    }
    shader_fbm(
        uv_add(
            uv_add(uv_mul(uv, size), uv_splat(c_noise)),
            [ctx.time * time_coeff, 0.0],
        ),
        seed,
        size,
        octaves,
        [1.0, 1.0],
    )
}

fn circle_noise_shader(uv: [f32; 2], seed: f32, size: f32) -> f32 {
    let uv_y = uv[1].floor();
    let shifted_x = uv[0] + uv_y * 0.31;
    let f = [fract(shifted_x), fract(uv[1])];
    let h = shader_rand([shifted_x.floor(), uv_y], seed, size, [1.0, 1.0]);
    let m = len([f[0] - 0.25 - h * 0.5, f[1] - 0.25 - h * 0.5]);
    let r = h * 0.25;
    smoothstep(0.0, r, m * 0.75)
}

fn shader_fbm_untiled(coord: [f32; 2], seed: f32, octaves: usize) -> f32 {
    let mut value = 0.0;
    let mut scale = 0.5;
    let mut c = coord;
    for _ in 0..octaves {
        value += shader_noise_untiled(c, seed) * scale;
        c = uv_mul(c, 2.0);
        scale *= 0.5;
    }
    value
}

fn shader_noise_untiled(coord: [f32; 2], seed: f32) -> f32 {
    let i = [coord[0].floor(), coord[1].floor()];
    let f = [fract(coord[0]), fract(coord[1])];
    let a = shader_rand_untiled(i, seed);
    let b = shader_rand_untiled([i[0] + 1.0, i[1]], seed);
    let c = shader_rand_untiled([i[0], i[1] + 1.0], seed);
    let d = shader_rand_untiled([i[0] + 1.0, i[1] + 1.0], seed);
    let cubic = [
        f[0] * f[0] * (3.0 - 2.0 * f[0]),
        f[1] * f[1] * (3.0 - 2.0 * f[1]),
    ];
    mix(a, b, cubic[0]) + (c - a) * cubic[1] * (1.0 - cubic[0]) + (d - b) * cubic[0] * cubic[1]
}

fn dither_shader(uv_pixel: [f32; 2], uv_real: [f32; 2], pixels: f32) -> bool {
    positive_mod(uv_pixel[0] + uv_real[1], 2.0 / pixels) <= 1.0 / pixels
}

fn crater_circle_tiled(uv: [f32; 2], seed: f32, size: f32) -> f32 {
    let uv_y = uv[1].floor();
    let shifted_x = uv[0] + uv_y * 0.31;
    let f = [fract(shifted_x), fract(uv[1])];
    let h = shader_rand([shifted_x.floor(), uv_y], seed, size, [1.0, 1.0]);
    let m = len([f[0] - 0.25 - h * 0.5, f[1] - 0.25 - h * 0.5]);
    let r = h * 0.25;
    smoothstep(r - 0.1 * r, r, m)
}

fn crater_circle_untiled(uv: [f32; 2], seed: f32) -> f32 {
    let uv_y = uv[1].floor();
    let shifted_x = uv[0] + uv_y * 0.31;
    let f = [fract(shifted_x), fract(uv[1])];
    let h = shader_rand_untiled([shifted_x.floor(), uv_y], seed);
    let m = len([f[0] - 0.25 - h * 0.5, f[1] - 0.25 - h * 0.5]);
    let r = h * 0.25;
    smoothstep(r - 0.1 * r, r, m)
}

fn crater_value_tiled(uv: [f32; 2], seed: f32, size: f32, time: f32, time_speed: f32) -> f32 {
    let mut c = 1.0;
    for i in 0..2 {
        let offset = (i + 1) as f32 + 10.0;
        let uvc = uv_add(
            uv_add(uv_mul(uv, size), [offset, offset]),
            [time * time_speed, 0.0],
        );
        c *= crater_circle_tiled(uvc, seed, size);
    }
    1.0 - c
}

fn crater_value_raw(uv: [f32; 2], seed: f32, size: f32, _time: f32, _time_speed: f32) -> f32 {
    let mut c = 1.0;
    for i in 0..2 {
        let offset = (i + 1) as f32 + 10.0;
        let uvc = uv_add(uv_mul(uv, size), [offset, offset]);
        c *= crater_circle_untiled(uvc, seed);
    }
    1.0 - c
}

fn step(edge: f32, x: f32) -> f32 {
    if x < edge {
        0.0
    } else {
        1.0
    }
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a * (1.0 - t) + b * t
}

fn fract(x: f32) -> f32 {
    x - x.floor()
}

fn positive_mod(x: f32, m: f32) -> f32 {
    ((x % m) + m) % m
}

fn uv_add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

fn uv_sub(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn uv_mul(a: [f32; 2], s: f32) -> [f32; 2] {
    [a[0] * s, a[1] * s]
}

fn uv_splat(v: f32) -> [f32; 2] {
    [v, v]
}

fn gas_giant(ctx: &RenderCtx<'_>, uv: [f32; 2], planet: &PixelPlanet) -> Rgba {
    let p = centered(uv);
    let _dist = len(p);
    if planet.planet_type == PlanetType::GasGiant2 && layer_visible(planet, 1) {
        let ring_col = gas_giant_ring(ctx, uv, planet, 0.251);
        if ring_col.a > 0 {
            return ring_col;
        }
    }
    if planet.planet_type == PlanetType::GasGiant1 {
        let mut color = Rgba::TRANSPARENT;
        if layer_visible(planet, 0) {
            color = cloud_shader(
                ctx,
                uv,
                &planet.palette.colors()[0..4],
                9.0,
                5,
                0.0,
                1.0,
                0.692,
                0.666,
                0.09,
            );
        }
        if layer_visible(planet, 1) {
            let c2 = cloud_shader(
                ctx,
                uv,
                &planet.palette.colors()[4..8],
                9.0,
                5,
                planet.cloud_cover,
                1.0,
                0.439,
                0.746,
                0.09,
            );
            color = c2.blend_over(color);
        }
        return color;
    }
    if planet.planet_type == PlanetType::GasGiant2 {
        if !layer_visible(planet, 0) {
            return Rgba::TRANSPARENT;
        }
        return gas_giant_layers(ctx, uv, planet, 0.08);
    }
    // fallback for other gas? none
    Rgba::TRANSPARENT
}

fn black_hole(ctx: &RenderCtx<'_>, uv: [f32; 2], planet: &PixelPlanet) -> Rgba {
    // Full port for BlackHole + BlackHoleRing
    // First try disk/ring if visible (drawn on top)
    if layer_visible(planet, 1) {
        let ring_col = black_hole_disk(ctx, uv, planet);
        if ring_col.a > 0 {
            return ring_col;
        }
    }
    if layer_visible(planet, 0) {
        return black_hole_center(ctx, uv, planet);
    }
    Rgba::TRANSPARENT
}

fn black_hole_center(ctx: &RenderCtx<'_>, uv_real: [f32; 2], planet: &PixelPlanet) -> Rgba {
    let pixels = ctx.pixels;
    let uv = pixelize(uv_real, pixels);
    let d_to_center = distance(uv, [0.5, 0.5]);
    let cols = planet.palette.colors();
    let mut col = if cols.is_empty() { Rgba::WHITE } else { cols[0] };
    let radius = 0.247;
    let lw = 0.028;
    if d_to_center > radius - lw {
        col = cols.get(1).copied().unwrap_or(col);
    }
    if d_to_center > radius - lw * 0.5 {
        col = cols.get(2).copied().unwrap_or(col);
    }
    let a = step(d_to_center, radius);
    Rgba::new(col.r, col.g, col.b, (a * col.a as f32) as u8)
}

fn black_hole_disk(ctx: &RenderCtx<'_>, uv_real: [f32; 2], planet: &PixelPlanet) -> Rgba {
    let pixels = ctx.pixels;  // 300 effective for disk
    let mut uv = pixelize(uv_real, pixels);
    let dith = dither_shader(uv, uv_real, pixels);
    uv = rotate(uv, ctx.rotation);
    let uv2 = uv;
    uv[0] -= 0.5;
    uv[0] *= 1.3;
    uv[0] += 0.5;
    let wob = (ctx.time * 0.2 * 2.0).sin() * 0.01;  // ts=0.2 from tscn
    uv = rotate(uv, wob);
    let mut l_origin = [0.5f32, 0.5];
    let mut d_width = 0.065;
    let pers = 14.0;
    if uv[1] < 0.5 {
        let dd = distance([0.5, 0.5], uv);
        uv[1] += smoothstep(dd, 0.5, 0.2);
        d_width += smoothstep(dd, 0.5, 0.3);
        l_origin[1] -= smoothstep(dd, 0.5, 0.2);
    } else if uv[1] > 0.53 {
        let dd = distance([0.5, 0.5], uv);
        uv[1] -= smoothstep(dd, 0.4, 0.17);
        d_width += smoothstep(dd, 0.5, 0.2);
        l_origin[1] += smoothstep(dd, 0.5, 0.2);
    }
    let mut light_d = distance(
        [uv2[0] * pers, uv2[1] * pers],
        [l_origin[0] * pers, l_origin[1] * pers],
    ) * 0.3;
    let mut uv_center = [uv[0] - 0.0, uv[1] - 0.5];
    uv_center[0] *= pers;
    uv_center[1] *= pers;
    let center_d = distance(uv_center, [0.5, 0.0]);
    let mut disk = smoothstep(0.1 - d_width * 2.0, 0.5 - d_width, center_d)
        * smoothstep(center_d - d_width, center_d, 0.4);
    uv_center = rotate([uv_center[0], uv_center[1] + 0.5], ctx.time * 0.2 * 3.0);
    let size = 6.598;
    let oct = 3;
    disk *= shader_fbm(uv_center, shader_seed(ctx), size, oct, [2.0, 1.0]).powf(0.5);
    if dith || !ctx.dither {
        disk *= 1.2;
    }
    let n_p = 5.0 - 1.0;
    let posterized = ((disk + light_d) * n_p).floor().min(n_p);
    let cols = planet.palette.colors();
    let col = if posterized <= 1.0 {
        cols.get( (posterized * n_p) as usize % cols.len() ).copied().unwrap_or(Rgba::WHITE)
    } else {
        cols.get( 3 + ((posterized-1.0) * n_p) as usize % 3 ).copied().unwrap_or(Rgba::WHITE)  // approx dark after
    };
    let disk_a = step(0.15, disk);
    Rgba::new(col.r, col.g, col.b, (disk_a * col.a as f32) as u8)
}

fn galaxy(ctx: &RenderCtx<'_>, uv: [f32; 2], planet: &PixelPlanet) -> Rgba {
    if !layer_visible(planet, 0) {
        return Rgba::TRANSPARENT;
    }
    // Full port of Galaxy.gdshader using tscn params size=7, oct=1, tilt=3, n_layers=4, layer_h=0.4, zoom=1.375, swirl=-9, n=6, dither_size=2, ts=1.0
    let pixels = ctx.pixels;
    let uv = pixelize(uv, pixels);
    let dith = dither_shader(uv, uv, pixels);
    let mut uvv = [uv[0] * 1.375, uv[1] * 1.375];
    uvv[0] -= (1.375 - 1.0) / 2.0;
    uvv[1] -= (1.375 - 1.0) / 2.0;
    uvv = rotate(uvv, ctx.rotation);
    let uv2 = uvv;
    // for layers uv
    let mut uv_layers = uvv;
    uv_layers[1] *= 3.0;
    uv_layers[1] -= (3.0 - 1.0) / 2.0;
    let d_to_center = distance(uv_layers, [0.5, 0.5]);
    let rot = -9.0 * d_to_center.powf(0.4);
    let rotated = rotate(uv_layers, rot + ctx.time * 1.0);
    let f1 = shader_fbm(rotated, shader_seed(ctx), 7.0, 1, [1.0, 1.0]);
    let f1q = (f1 * 4.0).floor() / 4.0;
    let mut uv2l = uv2;
    uv2l[1] *= 3.0;
    uv2l[1] -= (3.0 - 1.0) / 2.0 + f1q * 0.4;
    let d2 = distance(uv2l, [0.5, 0.5]);
    let rot2 = -9.0 * d2.powf(0.4);
    let rotuv2 = rotate(uv2l, rot2 + ctx.time * 1.0);
    let f2 = shader_fbm( uv_add( rotuv2, [f1q * 10.0, f1q * 10.0] )  /* offset */ , shader_seed(ctx), 7.0, 1, [1.0,1.0]);
    let aa = step(f2 + d2, 0.7);
    let mut f2v = f2 * 2.3;
    if ctx.dither && dith {
        f2v *= 0.94;
    }
    f2v = (f2v * 6.0).floor().min(6.0);
    let cols = planet.palette.colors();
    let idx = f2v as usize;
    let col = cols.get( idx.min( cols.len().saturating_sub(1) ) ).copied().unwrap_or(Rgba::WHITE);
    Rgba::new(col.r, col.g, col.b, (aa * col.a as f32) as u8 )
}

fn star(ctx: &RenderCtx<'_>, uv: [f32; 2], planet: &PixelPlanet) -> Rgba {
    let mut col = Rgba::TRANSPARENT;
    // Blobs layer 0, time_coeff ~0.1
    if layer_visible(planet, 0) {
        col = star_blobs(ctx, uv, planet, 0.1);
    }
    // Star body layer 1, time 0.04 , note internal uses half pixels
    if layer_visible(planet, 1) {
        let s = star_body(ctx, uv, planet, 0.04);
        // star over blobs? blend or replace depending alpha
        if s.a > 0 { col = s; }  // or blend if needed, but star body opaque usually
    }
    // Flares layer 2 over, time ~0.06 or from k
    if layer_visible(planet, 2) {
        let f = star_flares(ctx, uv, planet, 0.06);
        col = f.blend_over(col);
    }
    if col.a == 0 && len(centered(uv)) > 0.5 { return Rgba::TRANSPARENT; }
    col
}

// Full port of GasPlanetLayers/GasLayers.gdshader for GasGiant2 body layer.
// Uses exact tscn params: size=10.107, oct=3, bands=0.892, n_colors=3, should_dither from ctx.
// time_coeff derived from .gd update k=0.004 * round(size)*2 = 0.08
fn gas_giant_layers(ctx: &RenderCtx<'_>, uv_real: [f32; 2], planet: &PixelPlanet, time_coeff: f32) -> Rgba {
    if !layer_visible(planet, 0) {
        return Rgba::TRANSPARENT;
    }
    let pixels = ctx.pixels;
    let mut uv = pixelize(uv_real, pixels);
    let light_d = distance(uv, ctx.light);
    let dith = dither_shader(uv, uv_real, pixels);
    let a = step(len([uv[0] - 0.5, uv[1] - 0.5]), 0.49999);
    if a == 0.0 {
        return Rgba::TRANSPARENT;
    }
    uv = rotate(uv, ctx.rotation);
    uv = spherify(uv);
    let seedv = shader_seed(ctx);
    let size = 10.107;
    let oct = 3;
    let bands = 0.892;
    let band = shader_fbm([0.0, uv[1] * size * bands], seedv, size, oct, [2.0, 1.0]);
    let mut turb = 0.0;
    for i in 0..10 {
        let off = (i + 1) as f32 + 10.0;
        turb += circle_noise_shader(
            uv_add(
                uv_add(uv_mul(uv_mul(uv, size), 0.3), [off, off]),
                [ctx.time * time_coeff, 0.0],
            ),
            seedv,
            size,
        );
    }
    let fbm1 = shader_fbm(uv_mul(uv, size), seedv, size, oct, [2.0, 1.0]);
    let mut fbm2c = uv_add(uv_mul([uv[0], uv[1] * 2.0], size), [fbm1, 0.0]);
    fbm2c = uv_add(fbm2c, [-ctx.time * time_coeff, 0.0]);
    fbm2c = uv_add(fbm2c, [turb, turb]);
    let mut fbm2 = shader_fbm(fbm2c, seedv, size, oct, [2.0, 1.0]);
    fbm2 *= band.powf(2.0) * 7.0;
    let light = fbm2 + light_d * 1.8;
    fbm2 += light_d.powf(1.0) - 0.3;
    fbm2 = smoothstep(-0.2, 4.0 - fbm2, light);
    if dith && ctx.dither {
        fbm2 *= 1.1;
    }
    let posterized = (fbm2 * 4.0).floor() / 2.0;
    let cols = planet.palette.colors();
    let n = 3usize;
    let col = if fbm2 < 0.625 {
        let idx = ((posterized * (n - 1) as f32) as usize).min(n - 1);
        cols[idx]
    } else {
        let idx = (((posterized - 1.0) * (n - 1) as f32) as usize).min(n - 1);
        cols[3 + idx]
    };
    Rgba::new(col.r, col.g, col.b, (a * col.a as f32) as u8)
}

// Full port of GasPlanetLayers/Ring.gdshader for GasGiant2 ring layer.
// tscn: size=15, oct=4, n=3, ring_width=0.127, pers=6, scale_rel=6, ts etc.
// time_coeff approx 0.251 from .gd 314.15*0.004*0.2
// Ring rotation = body + 0.7 from .gd set_rotates
fn gas_giant_ring(ctx: &RenderCtx<'_>, uv_real: [f32; 2], planet: &PixelPlanet, time_coeff: f32) -> Rgba {
    if !layer_visible(planet, 1) {
        return Rgba::TRANSPARENT;
    }
    let pixels = ctx.pixels;
    let mut uv = pixelize(uv_real, pixels);
    let light_d = distance(uv, ctx.light);
    let dith = dither_shader(uv, uv_real, pixels);
    let ring_rot = ctx.rotation + 0.7;
    uv = rotate(uv, ring_rot);
    let uv2 = uv;
    uv[0] -= 0.5;
    uv[0] *= 1.3;
    uv[0] += 0.5;
    let wobble = (ctx.time * time_coeff * 2.0).sin() * 0.01;  // ts baked in coeff
    uv = rotate(uv, wobble);
    let mut l_origin = [0.5, 0.5];
    let mut d_width = 0.127;
    let pers = 6.0;
    let scale_rel = 6.0;
    if uv[1] < 0.5 {
        let dd = distance([0.5, 0.5], uv);
        uv[1] += smoothstep(dd, 0.5, 0.2);
        d_width += smoothstep(dd, 0.5, 0.3);
        l_origin[1] -= smoothstep(dd, 0.5, 0.2);
    } else if uv[1] > 0.53 {
        let dd = distance([0.5, 0.5], uv);
        uv[1] -= smoothstep(dd, 0.4, 0.17);
        d_width += smoothstep(dd, 0.5, 0.2);
        l_origin[1] += smoothstep(dd, 0.5, 0.2);
    }
    let ld_p = distance(
        [uv2[0] * pers, uv2[1] * pers],
        [l_origin[0] * pers, l_origin[1] * pers],
    ) * 0.3;
    let mut uv_center = [uv[0], uv[1] - 0.5];
    uv_center[0] *= pers;
    uv_center[1] *= pers;
    let center_d = distance(uv_center, [0.5, 0.0]);
    let mut disk = smoothstep(0.1 - d_width * 2.0, 0.5 - d_width, center_d)
        * smoothstep(center_d - d_width, center_d, 0.4);
    if uv[1] < 0.5 {
        disk *= step(1.0 / scale_rel, distance(uv, [0.5, 0.5]));
    }
    uv_center = rotate(
        [uv_center[0], uv_center[1] + 0.5],
        ctx.time * time_coeff * 3.0,
    );
    let size = 15.0;
    let _oct = 4;
    disk *= shader_fbm(uv_center, shader_seed(ctx), size, _oct, [2.0, 1.0]).powf(0.5);
    if dith || !ctx.dither {
        disk *= 1.2;
    }
    let posterized = ((disk + ld_p.powf(2.0) * 2.0) * 4.0).floor() / 4.0;
    let poster = posterized.min(2.0);
    let cols = planet.palette.colors();
    let n = 3usize;
    let col = if poster <= 1.0 {
        let idx = (poster * (n - 1) as f32) as usize;
        cols[idx.min(n-1)]
    } else {
        let idx = ((poster - 1.0) * (n - 1) as f32) as usize;
        cols[3 + idx.min(n-1)]
    };
    let ring_a = step(0.28, disk);
    Rgba::new(col.r, col.g, col.b, (ring_a * col.a as f32) as u8)
}

// Star ports: 3 layers from tscn order Blobs (200px), Star (100px body), StarFlares (200px)
// time coeffs from .gd: blobs k=0.01 size~4.93 round5*2*0.01~0.1 ; star 0.005 size4.463 ~0.04 ; flares 0.015 size~50? but use 0.06 or from
// For star body, use half_pixels since its shader pixels=100 while output 200
fn star_blobs(ctx: &RenderCtx<'_>, uv_real: [f32; 2], planet: &PixelPlanet, time_coeff: f32) -> Rgba {
    if !layer_visible(planet, 0) { return Rgba::TRANSPARENT; }
    let pixels = ctx.pixels;  // 200
    let pixelized = pixelize(uv_real, pixels);
    let d = distance(pixelized, [0.5, 0.5]);
    let a = step(d, 0.49999);
    if a == 0.0 { return Rgba::TRANSPARENT; }
    let uv = rotate(pixelized, ctx.rotation);
    let angle = uv[0] - 0.5f32.atan2(uv[1] - 0.5);
    let mut c = 0.0;
    let size = 4.93;
    let _oct = 4;
    let seedv = shader_seed(ctx);
    let circle_amount = 2.0;
    let circle_size = 1.0;
    for i in 0..15 {
        let _r = shader_rand_untiled([i as f32, 0.0], seedv);  // approx untiled rand for this
        let circle_uv = [d, angle];
        c += star_circle(
            [circle_uv[0], circle_uv[1]],
            size,
            seedv,
            circle_amount,
            circle_size,
            ctx.time * time_coeff,
        );
    }
    c *= 0.37 - d;
    c = step(0.07, c - d);
    let cols = planet.palette.colors();
    let col = if cols.is_empty() { Rgba::WHITE } else { cols[0] };
    Rgba::new(col.r, col.g, col.b, (c * col.a as f32) as u8)
}

fn star_circle(uv: [f32; 2], _size: f32, seed: f32, amount: f32, csize: f32, _t: f32) -> f32 {
    let invert = 1.0 / amount;
    let mut u = uv;
    if (u[1] % (invert * 2.0)) < invert {
        u[0] += invert * 0.5;
    }
    let rand_co = [ (u[0] * amount).floor() / amount , (u[1]*amount).floor()/amount ];
    u = [ (u[0] % invert) * amount , (u[1] % invert)*amount ];
    let mut r = shader_rand_untiled(rand_co, seed);
    r = r.max(invert).min(1.0 - invert);
    let circle = distance(u, [r, r]);  // approx vec2(r) ? in shader vec2(r)
    smoothstep(circle, circle + 0.5, invert * csize * shader_rand_untiled( [rand_co[0]*1.5, rand_co[1]*1.5], seed ) )
}

fn star_body(ctx: &RenderCtx<'_>, uv_real: [f32; 2], planet: &PixelPlanet, time_coeff: f32) -> Rgba {
    if !layer_visible(planet, 1) { return Rgba::TRANSPARENT; }
    let pixels = ctx.pixels / 2.0;  // star shader uses 100 while output 200
    let mut pixelized = pixelize(uv_real, pixels);
    let a = step(distance(pixelized, [0.5, 0.5]), 0.49999);
    if a == 0.0 { return Rgba::TRANSPARENT; }
    let dith = dither_shader(pixelized, uv_real, pixels);
    pixelized = rotate(pixelized, ctx.rotation);
    pixelized = spherify(pixelized);
    let ts = time_coeff;  // already eff
    let mut n = star_cells( [pixelized[0] - ts * 2.0, pixelized[1] ], 10.0, 1.0 );
    n *= star_cells( [pixelized[0] - ts * 1.0, pixelized[1] ], 20.0, 1.0 );
    n *= 2.0;
    n = n.clamp(0.0, 1.0);
    if dith || !ctx.dither {
        n *= 1.3;
    }
    let n_colors = 4;
    let interpolate = (n * (n_colors - 1) as f32).floor() / (n_colors - 1) as f32;
    let cols = planet.palette.colors();
    let idx = (interpolate * (n_colors - 1) as f32) as usize;
    let col = if cols.len() > 1 { cols[1 + idx.min(3)] } else { Rgba::WHITE };
    Rgba::new(col.r, col.g, col.b, (a * col.a as f32) as u8)
}

fn star_cells(p: [f32; 2], num_cells: f32, tiles: f32) -> f32 {
    let pp = [p[0] * num_cells, p[1] * num_cells];
    let mut d = 1.0e10f32;
    for xo in -1..=1 {
        for yo in -1..=1 {
            let mut tp = [pp[0].floor() + xo as f32, pp[1].floor() + yo as f32];
            let modt = num_cells / tiles;
            let h = star_hash2( [ (tp[0] % modt + modt) % modt , (tp[1] % modt + modt)%modt ] );
            tp[0] = pp[0] - tp[0] - h[0];
            tp[1] = pp[1] - tp[1] - h[1];
            d = d.min( tp[0]*tp[0] + tp[1]*tp[1] );
        }
    }
    d.sqrt()
}

fn star_hash2(p: [f32; 2]) -> [f32; 2] {
    let r = 523.0 * (p[0] * 53.3158 + p[1] * 43.6143).sin();
    [ (15.32354 * r).fract() , (17.25865 * r).fract() ]
}

fn star_flares(ctx: &RenderCtx<'_>, uv_real: [f32; 2], planet: &PixelPlanet, time_coeff: f32) -> Rgba {
    if !layer_visible(planet, 2) { return Rgba::TRANSPARENT; }
    let pixels = ctx.pixels;  // 200
    let pixelized = pixelize(uv_real, pixels);
    let dith = dither_shader(pixelized, uv_real, pixels);
    let uv = rotate(pixelized, ctx.rotation);
    let angle = (uv[0] - 0.5).atan2(uv[1] - 0.5);
    let dd = distance(pixelized, [0.5, 0.5]);
    let mut c = 0.0;
    let size = 50.0;  // from shader def
    let _oct = 4;
    let seedv = shader_seed(ctx);
    let amount = 5.0;
    let csize = 1.0;
    let storm_w = 0.3;
    let storm_dw = 0.07;
    let _scale = 1.0;
    for i in 0..15 {
        let r = shader_rand_untiled([i as f32, 100.0], seedv);
        let cu = [dd, angle];
        c += star_circle( [cu[0], cu[1]], size, seedv, amount, csize, ctx.time * time_coeff - (1.0/dd)*0.1 + r );
    }
    let _n2 = shader_fbm( [dd, angle], seedv, size, _oct, [1.0,1.0] );  // approx, shader uses fbm for n2
    c *= 1.5;
    let n22 = shader_fbm( uv_add( [dd, angle], [100.0,100.0] ), seedv, size, _oct, [1.0,1.0] );
    c -= n22 * 0.1;
    let mut aa = 0.0;
    if 1.0 - dd > c {
        if c > storm_w - storm_dw + dd && (dith || !ctx.dither) {
            aa = 1.0;
        } else if c > storm_w + dd {
            aa = 1.0;
        }
    }
    let _interp = (n22 + c).floor();
    let cols = planet.palette.colors();
    let col = if cols.len() > 4 { cols[4] } else { Rgba::WHITE };
    aa *= step(n22 * 0.25, dd);
    Rgba::new(col.r, col.g, col.b, (aa * col.a as f32) as u8)
}

fn terrain_color(ctx: &RenderCtx<'_>, value: f32, start: usize, len: usize) -> Rgba {
    let colors = ctx.palette.colors();
    if colors.is_empty() {
        return Rgba::WHITE;
    }
    let end = (start + len).min(colors.len()).max(start + 1);
    let span = &colors[start.min(colors.len() - 1)..end];
    let index = (value.clamp(0.0, 0.999) * span.len() as f32) as usize;
    span[index.min(span.len() - 1)]
}

fn layer_visible(planet: &PixelPlanet, index: usize) -> bool {
    planet
        .layers
        .get(index)
        .map(|layer| layer.visible)
        .unwrap_or(true)
}

fn light_amount(ctx: &RenderCtx<'_>, uv: [f32; 2], radial: f32) -> f32 {
    let d = len([uv[0] - ctx.light[0], uv[1] - ctx.light[1]]);
    (1.2 - d * 1.15 - radial.powf(4.0) * 0.45).clamp(0.28, 1.25)
}

fn centered(uv: [f32; 2]) -> [f32; 2] {
    [uv[0] * 2.0 - 1.0, uv[1] * 2.0 - 1.0]
}

fn len(v: [f32; 2]) -> f32 {
    (v[0] * v[0] + v[1] * v[1]).sqrt()
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    len([a[0] - b[0], a[1] - b[1]])
}

fn rotate(uv: [f32; 2], angle: f32) -> [f32; 2] {
    let c = angle.cos();
    let s = angle.sin();
    let x = uv[0] - 0.5;
    let y = uv[1] - 0.5;
    [x * c - y * s + 0.5, x * s + y * c + 0.5]
}

fn spherify(uv: [f32; 2]) -> [f32; 2] {
    let c = centered(uv);
    let z = (1.0 - (c[0] * c[0] + c[1] * c[1]).min(0.99)).sqrt();
    [c[0] / (z + 1.0) * 0.5 + 0.5, c[1] / (z + 1.0) * 0.5 + 0.5]
}

fn fbm(seed: u64, x: f32, y: f32, octaves: usize) -> f32 {
    let mut value = 0.0;
    let mut amp = 0.5;
    let mut fx = x;
    let mut fy = y;
    for i in 0..octaves {
        value += noise(seed ^ i as u64, fx, fy) * amp;
        fx *= 2.0;
        fy *= 2.0;
        amp *= 0.5;
    }
    value
}

fn noise(seed: u64, x: f32, y: f32) -> f32 {
    let x0 = x.floor();
    let y0 = y.floor();
    let xf = x - x0;
    let yf = y - y0;
    let fade = |t: f32| t * t * (3.0 - 2.0 * t);
    let a = rand2(seed, x0 as i32, y0 as i32);
    let b = rand2(seed, x0 as i32 + 1, y0 as i32);
    let c = rand2(seed, x0 as i32, y0 as i32 + 1);
    let d = rand2(seed, x0 as i32 + 1, y0 as i32 + 1);
    let u = fade(xf);
    let v = fade(yf);
    let ab = a + (b - a) * u;
    let cd = c + (d - c) * u;
    ab + (cd - ab) * v
}

fn rand2(seed: u64, x: i32, y: i32) -> f32 {
    let mut n = seed
        ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    n ^= n >> 30;
    n = n.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    n ^= n >> 27;
    n = n.wrapping_mul(0x94D0_49BB_1331_11EB);
    ((n ^ (n >> 31)) as f64 / u64::MAX as f64) as f32
}

// Godot 3 PCG32-based RNG to replicate set_seed randf_range exactly for cloud_cover etc.
// Uses the same pcg32_srandom / random and the randf bit manipulation from Godot's RandomPCG.
const PCG_DEFAULT_INC: u64 = 1442695040888963407u64;

struct GodotPcg {
    state: u64,
    inc: u64,
}

impl GodotPcg {
    fn new(initstate: u64, initseq: u64) -> Self {
        let mut rng = Self { state: 0, inc: 0 };
        rng.srandom(initstate, initseq);
        rng
    }

    fn srandom(&mut self, initstate: u64, initseq: u64) {
        self.state = 0;
        self.inc = (initseq << 1) | 1;
        let _ = self.random();
        self.state = self.state.wrapping_add(initstate);
        let _ = self.random();
    }

    fn random(&mut self) -> u32 {
        let oldstate = self.state;
        self.state = oldstate
            .wrapping_mul(6364136223846793005u64)
            .wrapping_add(self.inc | 1);
        let xorshifted = (((oldstate >> 18) ^ oldstate) >> 27) as u32;
        let rot = (oldstate >> 59) as u32;
        (xorshifted >> rot) | (xorshifted << ((32u32.wrapping_sub(rot)) & 31))
    }

    fn randf(&mut self) -> f32 {
        let proto_exp_offset = self.random();
        if proto_exp_offset == 0 {
            return 0.0;
        }
        let clz = proto_exp_offset.leading_zeros() as i32;
        let m = (self.random() | 0x8000_0001u32) as f32;
        m * 2.0f32.powi(-32 - clz)
    }
}

fn godot_randf_range(sd: u64, from: f32, to: f32) -> f32 {
    // After `seed(sd)` in Godot (using default inc), the next randf_range.
    let mut rng = GodotPcg::new(sd, PCG_DEFAULT_INC);
    from + rng.randf() * (to - from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_pixels() {
        let mut planet = PixelPlanet::new(PlanetType::TerranWet, PlanetConfig::default());
        planet.set_pixels(1);
        assert_eq!(planet.config().pixels, MIN_PIXELS);
        planet.set_pixels(10_000);
        assert_eq!(planet.config().pixels, MAX_PIXELS);
    }

    #[test]
    fn palette_import_pads_to_expected_len() {
        let palette = Palette::parse_hex_list("#FFFFFF\n#000000", 4);
        assert_eq!(palette.colors().len(), 4);
        assert_eq!(palette.colors()[2], Rgba::TRANSPARENT);
    }

    #[test]
    fn all_planets_render_non_empty() {
        for planet_type in PlanetType::ALL {
            let mut planet = PixelPlanet::new(planet_type, PlanetConfig::default());
            planet.set_pixels(32);
            let image = planet.render();
            assert_eq!(image.width, planet.output_size());
            assert!(image.pixels.iter().any(|p| p.a > 0), "{planet_type}");
        }
    }

    #[test]
    fn godot_rand_matches_range_and_set_seed_covers() {
        // default sd
        let sd = 2_660_251_444u64;
        let c = godot_randf_range(sd, 0.35, 0.6);
        assert!(c >= 0.35 && c <= 0.6, "{}", c);
        let mut p = PixelPlanet::new(PlanetType::TerranWet, PlanetConfig { seed: sd, ..Default::default() });
        assert!(p.cloud_cover >= 0.35 && p.cloud_cover <= 0.6);
        // set_seed recomputes
        p.set_seed(123456);
        let c2 = godot_randf_range(123456, 0.35, 0.6);
        // just check it uses it
        assert!((p.cloud_cover - c2).abs() < 1e-6 || p.planet_type != PlanetType::TerranWet);
    }
}
