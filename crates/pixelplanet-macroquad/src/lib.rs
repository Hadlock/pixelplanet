use anyhow::{Context, Result};
use macroquad::prelude::*;
use pixelplanet_core::{ImageData, PixelPlanet};
use std::path::Path;

pub use pixelplanet_core;

#[derive(Debug, Default)]
pub struct PlanetRenderer {
    background_seed: u64,
}

impl PlanetRenderer {
    pub fn new() -> Self {
        Self {
            background_seed: 0xC0DE_2026,
        }
    }

    pub fn draw_preview(&mut self, planet: &PixelPlanet, rect: Rect) {
        let image = planet.render();
        let texture = texture_from_image(&image);
        let scale = (rect.w / image.width as f32).min(rect.h / image.height as f32);
        let width = image.width as f32 * scale;
        let height = image.height as f32 * scale;
        let x = rect.x + (rect.w - width) * 0.5;
        let y = rect.y + (rect.h - height) * 0.5;
        draw_texture_ex(
            &texture,
            x,
            y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(width, height)),
                ..Default::default()
            },
        );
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
