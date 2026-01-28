use std::error::Error;

use ab_glyph::{FontArc, PxScale};
use image::{self, DynamicImage, ImageBuffer, Rgba, RgbaImage, imageops};
use imageproc::drawing::{draw_filled_rect_mut, draw_text_mut};
use imageproc::rect::Rect;
use sea_orm::prelude::Decimal;

/// Visual layout constants
const WIDTH: u32 = 800;
const ROW_HEIGHT: i32 = 90;
const HEADER_HEIGHT: i32 = 100;

/// Colors (RGBA)
const BG_COLOR: [u8; 4] = [25, 25, 25, 255];
const HEADER_BG_COLOR: [u8; 4] = [50, 50, 50, 255];
const ROW_EVEN_COLOR: [u8; 4] = [35, 35, 35, 255];
const ROW_ODD_COLOR: [u8; 4] = [45, 45, 45, 255];
const TEXT_COLOR: [u8; 4] = [255, 255, 255, 255];

/// A single leaderboard row entry.
pub struct LeaderboardEntry {
    pub rank: u32,
    pub name: String,
    pub victories: u32,
    pub avatar: Option<DynamicImage>,
}

impl LeaderboardEntry {
    pub fn new(rank: u32, name: impl Into<String>, victories: u32, _score: Decimal) -> Self {
        LeaderboardEntry {
            rank,
            name: name.into(),
            victories,
            avatar: None,
        }
    }
}

/// Apply a circular anti-aliased mask to `img` in-place. The mask is centered
/// in the image and has a radius equal to min(width,height)/2. The mask
/// computes a smooth alpha ramp across an AA band to avoid hard edges.
///
/// This modifies the alpha channel of pixels and leaves RGB as-is (not premultiplied).
fn apply_circular_mask_aa(img: &mut RgbaImage) {
    let (w, h) = img.dimensions();
    let cx = (w as f32) / 2.0;
    let cy = (h as f32) / 2.0;
    let radius = (w.min(h) as f32) / 2.0;

    // Width (in pixels) of the anti-alias band. A bit larger gives smoother edge.
    // Tune this depending on avatar size; for 48-80px avatars 1.5-3.0 works well.
    let aa_band = 2.0_f32;

    // For each pixel compute coverage by sampling 4 subpixel locations (2x2)
    // and averaging — this produces a softer, higher-quality edge without
    // expensive convolution.
    let subs = [0.25_f32, 0.75_f32];

    for (x, y, pixel) in img.enumerate_pixels_mut() {
        // original alpha
        let orig_alpha = pixel[3] as f32 / 255.0;

        // Average mask over subpixel samples
        let mut acc = 0.0_f32;
        for &ox in &subs {
            for &oy in &subs {
                let fx = x as f32 + ox;
                let fy = y as f32 + oy;
                let dx = fx - cx;
                let dy = fy - cy;
                let dist = (dx * dx + dy * dy).sqrt();

                // Compute linear coverage factor in [0,1] across the AA band
                let cov = if dist <= radius - aa_band {
                    1.0
                } else if dist >= radius + aa_band {
                    0.0
                } else {
                    // linear interpolation across the band
                    (radius + aa_band - dist) / (2.0 * aa_band)
                };

                // Apply a smoothstep to the linear coverage for a nicer falloff
                let s = cov.max(0.0).min(1.0);
                let smooth = s * s * (3.0 - 2.0 * s);

                acc += smooth;
            }
        }
        let mask = (acc / 4.0).max(0.0).min(1.0);

        // Compose mask with original alpha
        let out_alpha = (orig_alpha * mask).max(0.0).min(1.0);
        pixel[3] = (out_alpha * 255.0).round() as u8;

        // Optionally premultiply RGB by alpha; image::imageops::overlay expects
        // straight alpha, but premultiplying gives cleaner interpolation in some cases.
        // Here we leave RGB untouched to keep straight alpha semantics.
    }
}

pub fn render_leaderboard(entries: Vec<LeaderboardEntry>) -> Result<DynamicImage, Box<dyn Error>> {
    // compute total height
    let rows = entries.len() as i32;
    let height = HEADER_HEIGHT + rows * ROW_HEIGHT;

    // create base image and fill background
    let mut img: RgbaImage = ImageBuffer::from_pixel(WIDTH, height as u32, Rgba(BG_COLOR));

    // draw header background strip
    let header_rect = Rect::at(0, 0).of_size(WIDTH, HEADER_HEIGHT as u32);
    draw_filled_rect_mut(&mut img, header_rect, Rgba(HEADER_BG_COLOR));

    // load font via ab_glyph (embedded)
    let font_bytes: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/static/fonts/outfit.ttf"
    ));
    let font = FontArc::try_from_vec(font_bytes.to_vec())?;

    // column labels
    let label_scale = PxScale::from(30.0);
    let col_y = HEADER_HEIGHT / 2 - 15;
    draw_text_mut(
        &mut img,
        Rgba(TEXT_COLOR),
        15,
        col_y,
        label_scale,
        &font,
        "Rank",
    );
    draw_text_mut(
        &mut img,
        Rgba(TEXT_COLOR),
        190,
        col_y,
        label_scale,
        &font,
        "Pseudo",
    );
    draw_text_mut(
        &mut img,
        Rgba(TEXT_COLOR),
        680,
        col_y,
        label_scale,
        &font,
        "Victories",
    );

    // preload medal icons embedded
    let medal_gold = image::load_from_memory(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/static/images/medal_gold.png"
    )))?
    .resize_exact(50, 50, imageops::FilterType::Lanczos3)
    .to_rgba8();

    let medal_silver = image::load_from_memory(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/static/images/medal_silver.png"
    )))?
    .resize_exact(50, 50, imageops::FilterType::Lanczos3)
    .to_rgba8();

    let medal_bronze = image::load_from_memory(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/static/images/medal_bronze.png"
    )))?
    .resize_exact(50, 50, imageops::FilterType::Lanczos3)
    .to_rgba8();

    // iterate and draw rows
    for (i, entry) in entries.iter().enumerate() {
        let y = HEADER_HEIGHT + (i as i32) * ROW_HEIGHT;

        // row background
        let row_color = if i % 2 == 0 {
            ROW_EVEN_COLOR
        } else {
            ROW_ODD_COLOR
        };
        let row_rect = Rect::at(0, y).of_size(WIDTH, ROW_HEIGHT as u32);
        draw_filled_rect_mut(&mut img, row_rect, Rgba(row_color));

        // draw rank or medal
        let rank_x = 30;
        let rank_y = y + (ROW_HEIGHT / 2) - 20;
        match entry.rank {
            1 => {
                imageops::overlay(
                    &mut img,
                    &medal_gold,
                    (rank_x - 15) as i64,
                    (rank_y - 10) as i64,
                );
            }
            2 => {
                imageops::overlay(
                    &mut img,
                    &medal_silver,
                    (rank_x - 15) as i64,
                    (rank_y - 10) as i64,
                );
            }
            3 => {
                imageops::overlay(
                    &mut img,
                    &medal_bronze,
                    (rank_x - 15) as i64,
                    (rank_y - 10) as i64,
                );
            }
            _ => {
                let rscale = PxScale::from(24.0);
                draw_text_mut(
                    &mut img,
                    Rgba(TEXT_COLOR),
                    rank_x,
                    rank_y,
                    rscale,
                    &font,
                    &format!("{}", entry.rank),
                );
            }
        }

        // avatar: resize -> apply circular anti-aliased mask -> overlay
        if let Some(av) = &entry.avatar {
            // target size for avatars
            let target = 56u32;

            // resize preserving aspect and crop by thumbnail (keeps aspect and fits)
            let mut thumb = av.thumbnail(target, target).to_rgba8();

            // If thumbnail is not exactly square, we center-crop into square buffer
            let (tw, th) = thumb.dimensions();
            if tw != target || th != target {
                // create square buffer and paste centered
                let mut square = ImageBuffer::from_pixel(target, target, Rgba([0, 0, 0, 0]));
                let ox = ((target as i32 - tw as i32) / 2).max(0) as u32;
                let oy = ((target as i32 - th as i32) / 2).max(0) as u32;
                imageops::overlay(&mut square, &thumb, ox as i64, oy as i64);
                thumb = square;
            }

            // Apply smooth circular mask
            apply_circular_mask_aa(&mut thumb);

            // Overlay on main image
            let avatar_x = 100;
            let avatar_y = y + 15;
            imageops::overlay(&mut img, &thumb, avatar_x as i64, avatar_y as i64);
        }

        // draw name
        let name_x = 190;
        let name_y = y + (ROW_HEIGHT / 2) - 15;
        let name_scale = PxScale::from(30.0);
        draw_text_mut(
            &mut img,
            Rgba(TEXT_COLOR),
            name_x,
            name_y,
            name_scale,
            &font,
            &entry.name,
        );

        // draw victories
        let vic_x = 680;
        let vic_scale = PxScale::from(30.0);
        draw_text_mut(
            &mut img,
            Rgba(TEXT_COLOR),
            vic_x,
            name_y,
            vic_scale,
            &font,
            &entry.victories.to_string(),
        );
    }

    Ok(DynamicImage::ImageRgba8(img))
}
