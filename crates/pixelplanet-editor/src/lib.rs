use macroquad::prelude::*;
use pixelplanet_core::{PixelPlanet, PlanetType, Rgba, MAX_PIXELS, MIN_PIXELS};
use pixelplanet_macroquad::PlanetRenderer;

#[derive(Debug)]
pub struct Editor {
    seed_text: String,
    pixels_text: String,
    palette_text: String,
    export_message: String,
    selected_color: usize,
    active_input: Option<InputField>,
    spritesheet_columns: u32,
    spritesheet_rows: u32,
    spritesheet_margin: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InputField {
    Seed,
    Pixels,
}

impl Editor {
    pub fn new(planet: &PixelPlanet) -> Self {
        Self {
            seed_text: planet.config().seed.to_string(),
            pixels_text: planet.config().pixels.to_string(),
            palette_text: planet.palette().to_hex_lines(),
            export_message: String::new(),
            selected_color: 0,
            active_input: None,
            spritesheet_columns: 8,
            spritesheet_rows: 4,
            spritesheet_margin: 0,
        }
    }

    pub fn draw(&mut self, planet: &mut PixelPlanet, renderer: &mut PlanetRenderer) {
        let panel_w = 360.0_f32.min(screen_width() * 0.45).max(280.0);
        let preview = Rect::new(0.0, 0.0, screen_width() - panel_w, screen_height());
        let panel = Rect::new(preview.w, 0.0, panel_w, screen_height());

        renderer.draw_starfield(preview, get_time() as f32);
        renderer.draw_preview(planet, preview);
        self.handle_preview_light(planet, preview);
        self.draw_panel(panel, planet, renderer);
    }

    fn handle_preview_light(&self, planet: &mut PixelPlanet, preview: Rect) {
        if !is_mouse_button_down(MouseButton::Left) {
            return;
        }
        let (mx, my) = mouse_position();
        if !preview.contains(vec2(mx, my)) {
            return;
        }
        planet.set_light([(mx - preview.x) / preview.w, (my - preview.y) / preview.h]);
    }

    fn draw_panel(&mut self, panel: Rect, planet: &mut PixelPlanet, renderer: &PlanetRenderer) {
        draw_rectangle(
            panel.x,
            panel.y,
            panel.w,
            panel.h,
            Color::new(0.0, 0.0, 0.0, 0.92),
        );
        let mut y = panel.y + 12.0;
        let x = panel.x + 14.0;
        let w = panel.w - 28.0;

        draw_text("PLANET TYPE:", x, y + 20.0, 22.0, WHITE);
        y += 28.0;
        if button(x, y, 36.0, 28.0, "<") {
            planet.set_planet_type(planet.planet_type().previous());
            self.sync_from_planet(planet);
        }
        draw_text(
            planet.planet_type().display_name(),
            x + 48.0,
            y + 21.0,
            24.0,
            SKYBLUE,
        );
        if button(x + w - 36.0, y, 36.0, 28.0, ">") {
            planet.set_planet_type(planet.planet_type().next());
            self.sync_from_planet(planet);
        }
        y += 44.0;

        draw_text("PREVIEW: GPU SHADERS (green label on planet)", x, y + 16.0, 16.0, LIME);
        y += 28.0;

        draw_text("SEED:", x, y + 20.0, 22.0, WHITE);
        if button(x + w - 96.0, y, 96.0, 28.0, "RAND") {
            planet.randomize_seed();
            self.seed_text = planet.config().seed.to_string();
        }
        y += 30.0;
        input_box(
            x,
            y,
            w,
            30.0,
            &mut self.seed_text,
            InputField::Seed,
            &mut self.active_input,
        );
        if let Ok(seed) = self.seed_text.parse::<u64>() {
            planet.set_seed(seed);
        }
        y += 44.0;

        draw_text("PIXELS:", x, y + 20.0, 22.0, WHITE);
        y += 30.0;
        input_box(
            x,
            y,
            w,
            30.0,
            &mut self.pixels_text,
            InputField::Pixels,
            &mut self.active_input,
        );
        if let Ok(pixels) = self.pixels_text.parse::<u32>() {
            planet.set_pixels(pixels.clamp(MIN_PIXELS, MAX_PIXELS));
        }
        y += 44.0;

        let mut rotation = planet.config().rotation;
        if slider(
            x,
            y,
            w,
            "ROTATION",
            &mut rotation,
            0.0,
            std::f32::consts::TAU,
        ) {
            planet.set_rotation(rotation);
        }
        y += 50.0;

        if button(
            x,
            y,
            120.0,
            30.0,
            if planet.config().dither {
                "DITHER ON"
            } else {
                "DITHER OFF"
            },
        ) {
            planet.set_dither(!planet.config().dither);
        }
        if button(x + 134.0, y, 120.0, 30.0, "RANDOM") {
            planet.randomize_palette();
            self.palette_text = planet.palette().to_hex_lines();
        }
        if button(x + 268.0, y, w - 268.0, 30.0, "RESET") {
            planet.reset_palette();
            self.palette_text = planet.palette().to_hex_lines();
        }
        y += 46.0;

        draw_text("COLORS:", x, y + 18.0, 22.0, WHITE);
        y += 28.0;
        let swatch = 28.0;
        let mut sx = x;
        let mut sy = y;
        for (i, color) in planet.palette().colors().iter().copied().enumerate() {
            if sx + swatch > x + w {
                sx = x;
                sy += swatch + 8.0;
            }
            let mq = mq_color(color);
            draw_rectangle(sx, sy, swatch, swatch, mq);
            draw_rectangle_lines(
                sx,
                sy,
                swatch,
                swatch,
                if i == self.selected_color { 3.0 } else { 1.0 },
                WHITE,
            );
            if clicked(Rect::new(sx, sy, swatch, swatch)) {
                self.selected_color = i;
            }
            sx += swatch + 8.0;
        }
        y = sy + swatch + 18.0;

        for channel in 0..3 {
            if let Some(current) = planet.palette().colors().get(self.selected_color).copied() {
                let mut color = current;
                let (label, component) = match channel {
                    0 => ("R", &mut color.r),
                    1 => ("G", &mut color.g),
                    _ => ("B", &mut color.b),
                };
                let mut value = *component as f32;
                if slider(x, y, w, label, &mut value, 0.0, 255.0) {
                    *component = value as u8;
                    planet.palette_mut().set_color(self.selected_color, color);
                    self.palette_text = planet.palette().to_hex_lines();
                }
                y += 42.0;
            }
        }

        draw_text("LAYERS:", x, y + 20.0, 22.0, WHITE);
        y += 30.0;
        for i in 0..planet.layers().len() {
            let layer = &planet.layers()[i];
            let label = if layer.visible {
                format!("{} ON", layer.name)
            } else {
                format!("{} OFF", layer.name)
            };
            if button(x, y, w, 28.0, &label) {
                planet.toggle_layer(i);
            }
            y += 34.0;
        }

        draw_text("EXPORT:", x, y + 20.0, 22.0, WHITE);
        y += 30.0;
        if button(x, y, 86.0, 30.0, "PNG") {
            match renderer.export_png(planet, export_name(planet, "png")) {
                Ok(()) => self.export_message = "saved png".to_owned(),
                Err(err) => self.export_message = err.to_string(),
            }
        }
        if button(x + 96.0, y, 126.0, 30.0, "SPRITESHEET") {
            match renderer.export_spritesheet(
                planet,
                self.spritesheet_columns,
                self.spritesheet_rows,
                self.spritesheet_margin,
                export_name(planet, "spritesheet.png"),
            ) {
                Ok(()) => self.export_message = "saved spritesheet".to_owned(),
                Err(err) => self.export_message = err.to_string(),
            }
        }
        y += 42.0;

        draw_text(&self.export_message, x, y + 18.0, 18.0, GRAY);
    }

    fn sync_from_planet(&mut self, planet: &PixelPlanet) {
        self.seed_text = planet.config().seed.to_string();
        self.pixels_text = planet.config().pixels.to_string();
        self.palette_text = planet.palette().to_hex_lines();
        self.selected_color = 0;
    }
}

fn button(x: f32, y: f32, w: f32, h: f32, label: &str) -> bool {
    let rect = Rect::new(x, y, w, h);
    let hover = contains_mouse(rect);
    draw_rectangle(
        x,
        y,
        w,
        h,
        if hover {
            Color::new(0.12, 0.16, 0.22, 1.0)
        } else {
            Color::new(0.04, 0.06, 0.09, 1.0)
        },
    );
    draw_rectangle_lines(x, y, w, h, 1.0, BLUE);
    draw_text(label, x + 8.0, y + h - 8.0, 20.0, WHITE);
    hover && is_mouse_button_pressed(MouseButton::Left)
}

fn input_box(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    value: &mut String,
    field: InputField,
    active_input: &mut Option<InputField>,
) {
    let rect = Rect::new(x, y, w, h);
    if is_mouse_button_pressed(MouseButton::Left) {
        *active_input = contains_mouse(rect).then_some(field);
    }
    let active = *active_input == Some(field);
    draw_rectangle(x, y, w, h, Color::new(0.02, 0.02, 0.025, 1.0));
    draw_rectangle_lines(x, y, w, h, if active { 2.0 } else { 1.0 }, DARKGRAY);
    draw_text(value.as_str(), x + 8.0, y + h - 8.0, 20.0, WHITE);

    if !active {
        return;
    }
    while let Some(ch) = get_char_pressed() {
        if ch.is_ascii_digit() {
            value.push(ch);
        }
    }
    if is_key_pressed(KeyCode::Backspace) {
        value.pop();
    }
}

fn slider(x: f32, y: f32, w: f32, label: &str, value: &mut f32, min: f32, max: f32) -> bool {
    draw_text(format!("{label}: {:.2}", *value), x, y + 16.0, 18.0, WHITE);
    let bar = Rect::new(x, y + 24.0, w, 8.0);
    draw_rectangle(bar.x, bar.y, bar.w, bar.h, DARKGRAY);
    let t = ((*value - min) / (max - min)).clamp(0.0, 1.0);
    draw_rectangle(bar.x, bar.y, bar.w * t, bar.h, SKYBLUE);
    if contains_mouse(Rect::new(bar.x, bar.y - 8.0, bar.w, bar.h + 16.0))
        && is_mouse_button_down(MouseButton::Left)
    {
        let (mx, _) = mouse_position();
        *value = min + ((mx - bar.x) / bar.w).clamp(0.0, 1.0) * (max - min);
        return true;
    }
    false
}

fn clicked(rect: Rect) -> bool {
    contains_mouse(rect) && is_mouse_button_pressed(MouseButton::Left)
}

fn contains_mouse(rect: Rect) -> bool {
    let (mx, my) = mouse_position();
    rect.contains(vec2(mx, my))
}

fn mq_color(color: Rgba) -> Color {
    Color::from_rgba(color.r, color.g, color.b, color.a)
}

fn export_name(planet: &PixelPlanet, suffix: &str) -> String {
    let name = planet
        .planet_type()
        .display_name()
        .replace(' ', "_")
        .to_lowercase();
    format!("{name}_{}.{}", planet.config().seed, suffix)
}

#[allow(dead_code)]
fn _assert_planet_type_is_public(_: PlanetType) {}
