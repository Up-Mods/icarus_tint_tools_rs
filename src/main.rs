use crate::dye_colors::DyeColors;
use env_logger::Env;
use image::{ImageReader, Rgba, RgbaImage};
use std::fs;
use std::num::ParseIntError;
use std::path::PathBuf;
use std::str::FromStr;
use strum::IntoEnumIterator;
use walkdir::WalkDir;

mod dye_colors;

struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8,
}

impl Default for Color {
    fn default() -> Self {
        Color {
            red: 255u8,
            green: 255u8,
            blue: 255u8,
            alpha: 255u8,
        }
    }
}

impl From<u32> for Color {
    fn from(value: u32) -> Self {
        let bytes: [u8; 4] = value.to_be_bytes();

        Color {
            red: bytes[0],
            green: bytes[1],
            blue: bytes[2],
            alpha: bytes[3],
        }
    }
}

impl FromStr for Color {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        u32::from_str_radix(s, 16).map(Into::into)
    }
}

fn main() -> anyhow::Result<()> {
    env_logger::init_from_env(Env::default().default_filter_or("info"));
    let input = PathBuf::from("input");

    let output = PathBuf::from("output");

    let mut count_in: usize = 0;
    let mut count_out: usize = 0;

    for e in WalkDir::new(&input)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| fs::metadata(e.path()).ok().is_some_and(|m| m.is_file()))
    {
        let relative = e.path().strip_prefix(&input)?;
        let out = output.join(relative);

        fs::create_dir_all(out.parent().unwrap())?;

        log::info!("Processing: {path:?}", path = e.path());
        count_in += 1;
        let img = ImageReader::open(e.path())?.decode()?;

        for dye_color in DyeColors::iter() {
            let mut clone = img.clone();
            let Some(img) = clone.as_mut_rgba8() else {
                continue;
            };

            let color = dye_color.as_color();
            let t: Rgba<f32> = Rgba([
                color.red as f32 / 255f32,
                color.green as f32 / 255f32,
                color.blue as f32 / 255f32,
                color.alpha as f32 / 255f32,
            ]);
            tint(img, t);

            let out_path = out.with_file_name(format!(
                "{dye_color}_{name}",
                name = out.file_name().unwrap().to_str().unwrap()
            ));

            img.save(out_path)?;
            count_out += 1;
        }
    }

    log::info!("Processed {count_in} input files resulting in a total of {count_out} output files");

    Ok(())
}

fn tint(image: &mut RgbaImage, Rgba([tint_r, tint_g, tint_b, tint_a]): Rgba<f32>) {
    for Rgba([r, g, b, a]) in image.pixels_mut() {
        let red = (*r as f32) / 255f32;
        let green = (*g as f32) / 255f32;
        let blue = (*b as f32) / 255f32;
        let alpha = (*a as f32) / 255f32;

        *r = ((red * tint_r) * 255f32) as u8;
        *g = ((green * tint_g) * 255f32) as u8;
        *b = ((blue * tint_b) * 255f32) as u8;
        *a = ((alpha * tint_a) * 255f32) as u8;
    }
}
