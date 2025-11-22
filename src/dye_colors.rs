use crate::Color;
use strum::{Display, EnumIter};

#[derive(Display, Debug, Copy, Clone, EnumIter)]
#[strum(serialize_all = "snake_case")]
#[repr(u32)]
pub enum DyeColors {
    White = 16383998u32,
    Orange = 16351261u32,
    Magenta = 13061821u32,
    LightBlue = 3847130u32,
    Yellow = 16701501u32,
    Lime = 8439583u32,
    Pink = 15961002u32,
    Gray = 4673362u32,
    LightGray = 10329495u32,
    Cyan = 1481884u32,
    Purple = 8991416u32,
    Blue = 3949738u32,
    Brown = 8606770u32,
    Green = 6192150u32,
    Red = 11546150u32,
    Black = 1908001u32,
}

impl DyeColors {
    pub fn as_color(&self) -> Color {
        Color::from(self)
    }
}

impl From<&DyeColors> for Color {
    fn from(value: &DyeColors) -> Self {
        let arr: [u8; 4] = (*value as u32).to_be_bytes();

        Color {
            red: arr[1],
            green: arr[2],
            blue: arr[3],
            alpha: 255,
        }
    }
}
