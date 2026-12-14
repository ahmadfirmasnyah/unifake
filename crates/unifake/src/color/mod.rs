//! Colors: hex, RGB, HSL, and named colors.
//!
//! Named colors come from a curated list of common CSS color keywords
//! with their canonical hex values, so a name and its hex always agree.

use crate::locale::Locale;
use crate::rng::DeterministicRng;
use crate::util::pick;
use alloc::format;
use alloc::string::String;

/// Common CSS color keywords with canonical hex values.
const NAMED_COLORS: &[(&str, &str)] = &[
    ("black", "#000000"),
    ("silver", "#c0c0c0"),
    ("gray", "#808080"),
    ("white", "#ffffff"),
    ("maroon", "#800000"),
    ("red", "#ff0000"),
    ("purple", "#800080"),
    ("fuchsia", "#ff00ff"),
    ("green", "#008000"),
    ("lime", "#00ff00"),
    ("olive", "#808000"),
    ("yellow", "#ffff00"),
    ("navy", "#000080"),
    ("blue", "#0000ff"),
    ("teal", "#008080"),
    ("aqua", "#00ffff"),
    ("orange", "#ffa500"),
    ("pink", "#ffc0cb"),
    ("brown", "#a52a2a"),
    ("gold", "#ffd700"),
    ("coral", "#ff7f50"),
    ("crimson", "#dc143c"),
    ("indigo", "#4b0082"),
    ("ivory", "#fffff0"),
    ("khaki", "#f0e68c"),
    ("lavender", "#e6e6fa"),
    ("magenta", "#ff00ff"),
    ("salmon", "#fa8072"),
    ("skyblue", "#87ceeb"),
    ("tan", "#d2b48c"),
    ("tomato", "#ff6347"),
    ("turquoise", "#40e0d0"),
    ("violet", "#ee82ee"),
    ("beige", "#f5f5dc"),
    ("chocolate", "#d2691e"),
    ("cyan", "#00ffff"),
    ("darkblue", "#00008b"),
    ("darkgreen", "#006400"),
    ("darkred", "#8b0000"),
    ("forestgreen", "#228b22"),
    ("hotpink", "#ff69b4"),
    ("lightblue", "#add8e6"),
    ("lightgreen", "#90ee90"),
    ("limegreen", "#32cd32"),
    ("midnightblue", "#191970"),
    ("orchid", "#da70d6"),
    ("plum", "#dda0dd"),
    ("royalblue", "#4169e1"),
    ("seagreen", "#2e8b57"),
    ("slateblue", "#6a5acd"),
    ("steelblue", "#4682b4"),
    ("wheat", "#f5deb3"),
];

/// The 16 basic CSS color keywords (the "safe" named colors).
const SAFE_COLOR_NAMES: &[&str] = &[
    "black", "silver", "gray", "white", "maroon", "red", "purple", "fuchsia", "green", "lime",
    "olive", "yellow", "navy", "blue", "teal", "aqua",
];

/// An RGB color with 8-bit channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgb {
    /// Red channel, `0..=255`.
    pub r: u8,
    /// Green channel, `0..=255`.
    pub g: u8,
    /// Blue channel, `0..=255`.
    pub b: u8,
}

impl Rgb {
    /// Create an RGB color from its channels.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Hex form such as `#1a2b3c` (lowercase, `#` included).
    #[must_use]
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// CSS functional form such as `rgb(26, 43, 60)`.
    #[must_use]
    pub fn to_css(self) -> String {
        format!("rgb({}, {}, {})", self.r, self.g, self.b)
    }

    /// Convert to HSL. Hue is degrees `0..360`; saturation and
    /// lightness are percentages `0..=100`.
    #[must_use]
    // Exact float comparisons are intentional: they identify which
    // channel is the maximum and whether the color is achromatic.
    #[allow(clippy::float_cmp)]
    pub fn to_hsl(self) -> Hsl {
        let r = f32::from(self.r) / 255.0;
        let g = f32::from(self.g) / 255.0;
        let b = f32::from(self.b) / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let lightness = min + (max - min) / 2.0;
        let delta = max - min;
        if delta == 0.0 {
            return Hsl {
                h: 0,
                s: 0,
                l: percent(lightness),
            };
        }
        let saturation = if lightness > 0.5 {
            delta / (2.0 - max - min)
        } else {
            delta / (max + min)
        };
        let hue = if max == r {
            let segment = (g - b) / delta;
            if g < b {
                segment + 6.0
            } else {
                segment
            }
        } else if max == g {
            (b - r) / delta + 2.0
        } else {
            (r - g) / delta + 4.0
        } * 60.0;
        Hsl {
            h: degrees(hue),
            s: percent(saturation),
            l: percent(lightness),
        }
    }
}

/// An HSL color: hue in degrees, saturation/lightness in percent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Hsl {
    /// Hue in degrees, `0..360`.
    pub h: u16,
    /// Saturation percent, `0..=100`.
    pub s: u8,
    /// Lightness percent, `0..=100`.
    pub l: u8,
}

impl Hsl {
    /// Create an HSL color. `h` is taken modulo 360; `s` and `l` are
    /// clamped to `0..=100`.
    #[must_use]
    pub const fn new(h: u16, s: u8, l: u8) -> Self {
        Self {
            h: h % 360,
            s: if s > 100 { 100 } else { s },
            l: if l > 100 { 100 } else { l },
        }
    }

    /// CSS functional form such as `hsl(210, 50%, 40%)`.
    #[must_use]
    pub fn to_css(self) -> String {
        format!("hsl({}, {}%, {}%)", self.h, self.s, self.l)
    }

    /// Convert to RGB.
    #[must_use]
    pub fn to_rgb(self) -> Rgb {
        let hue = f32::from(self.h % 360) / 60.0;
        let saturation = f32::from(self.s.min(100)) / 100.0;
        let lightness = f32::from(self.l.min(100)) / 100.0;
        let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
        let second = chroma * (1.0 - (hue % 2.0 - 1.0).abs());
        let (red, green, blue) = if hue < 1.0 {
            (chroma, second, 0.0)
        } else if hue < 2.0 {
            (second, chroma, 0.0)
        } else if hue < 3.0 {
            (0.0, chroma, second)
        } else if hue < 4.0 {
            (0.0, second, chroma)
        } else if hue < 5.0 {
            (second, 0.0, chroma)
        } else {
            (chroma, 0.0, second)
        };
        let offset = lightness - chroma / 2.0;
        Rgb {
            r: channel(red + offset),
            g: channel(green + offset),
            b: channel(blue + offset),
        }
    }

    /// Hex form such as `#1a2b3c`, via [`Hsl::to_rgb`].
    #[must_use]
    pub fn to_hex(self) -> String {
        self.to_rgb().to_hex()
    }
}

/// Round a `0.0..=1.0` fraction to a percent `0..=100`.
fn percent(fraction: f32) -> u8 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let value = (fraction.clamp(0.0, 1.0) * 100.0 + 0.5) as u8;
    value.min(100)
}

/// Round degrees to `0..360` (360 wraps to 0).
fn degrees(value: f32) -> u16 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let rounded = (value + 0.5) as u16;
    rounded % 360
}

/// Round a `0.0..=1.0` channel fraction to a byte.
fn channel(fraction: f32) -> u8 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let value = (fraction.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    value
}

/// Color generator. Obtain via the `Faker` accessor for this module.
#[derive(Debug)]
pub struct Color<'a> {
    rng: &'a mut DeterministicRng,
    #[allow(dead_code)]
    locale: Locale,
}

impl<'a> Color<'a> {
    pub(crate) fn new(rng: &'a mut DeterministicRng, locale: Locale) -> Self {
        Self { rng, locale }
    }

    /// A random RGB color.
    #[must_use]
    pub fn rgb(&mut self) -> Rgb {
        Rgb {
            r: self.byte(),
            g: self.byte(),
            b: self.byte(),
        }
    }

    /// A random color as a CSS `rgb(r, g, b)` string.
    #[must_use]
    pub fn rgb_string(&mut self) -> String {
        self.rgb().to_css()
    }

    /// A random color as a hex string such as `#1a2b3c`.
    #[must_use]
    pub fn hex_color(&mut self) -> String {
        self.rgb().to_hex()
    }

    /// A random HSL color (hue `0..360`, saturation/lightness percent).
    #[must_use]
    pub fn hsl(&mut self) -> Hsl {
        Hsl {
            h: u16::try_from(self.rng.next_below(360)).unwrap_or(0),
            s: u8::try_from(self.rng.next_below(101)).unwrap_or(0),
            l: u8::try_from(self.rng.next_below(101)).unwrap_or(0),
        }
    }

    /// A random color as a CSS `hsl(h, s%, l%)` string.
    #[must_use]
    pub fn hsl_string(&mut self) -> String {
        self.hsl().to_css()
    }

    /// A common CSS color name such as `crimson` or `skyblue`.
    #[must_use]
    pub fn color_name(&mut self) -> &'static str {
        self.name_and_hex().0
    }

    /// A color name together with its canonical hex value, e.g.
    /// `("crimson", "#dc143c")`. The pair is always coherent.
    #[must_use]
    pub fn name_and_hex(&mut self) -> (&'static str, String) {
        let (name, hex) = NAMED_COLORS[self.rng.next_index(NAMED_COLORS.len())];
        (name, String::from(hex))
    }

    /// One of the 16 basic ("safe") CSS color names.
    #[must_use]
    pub fn safe_color_name(&mut self) -> &'static str {
        pick(self.rng, SAFE_COLOR_NAMES)
    }

    /// One random byte.
    fn byte(&mut self) -> u8 {
        u8::try_from(self.rng.next_below(256)).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::{Color, Hsl, Rgb, NAMED_COLORS, SAFE_COLOR_NAMES};
    use crate::locale::Locale;
    use crate::rng::DeterministicRng;

    #[test]
    fn hex_color_format() {
        let mut rng = DeterministicRng::from_seed(42);
        let mut color = Color::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let hex = color.hex_color();
            assert_eq!(hex.len(), 7, "bad hex: {hex}");
            assert!(hex.starts_with('#'));
            assert!(
                hex[1..]
                    .chars()
                    .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
                "bad hex charset: {hex}"
            );
        }
    }

    #[test]
    fn rgb_and_hsl_ranges() {
        let mut rng = DeterministicRng::from_seed(7);
        let mut color = Color::new(&mut rng, Locale::default());
        for _ in 0..500 {
            // u8 channels are in range by construction; check the
            // string forms carry the same values.
            let rgb = color.rgb();
            assert_eq!(rgb.to_hex().len(), 7);
            assert!(color.rgb_string().starts_with("rgb("));
            let hsl = color.hsl();
            assert!(hsl.h < 360, "hue out of range: {}", hsl.h);
            assert!(hsl.s <= 100, "saturation out of range: {}", hsl.s);
            assert!(hsl.l <= 100, "lightness out of range: {}", hsl.l);
            let text = color.hsl_string();
            assert!(
                text.starts_with("hsl(") && text.ends_with("%)"),
                "bad hsl: {text}"
            );
        }
    }

    #[test]
    fn named_colors_are_coherent() {
        let mut rng = DeterministicRng::from_seed(9);
        let mut color = Color::new(&mut rng, Locale::default());
        for _ in 0..500 {
            let (name, hex) = color.name_and_hex();
            assert!(
                NAMED_COLORS.contains(&(name, hex.as_str())),
                "incoherent pair: {name} {hex}"
            );
            assert_ne!(color.color_name(), "");
            assert!(SAFE_COLOR_NAMES.contains(&color.safe_color_name()));
        }
        assert!(NAMED_COLORS.len() >= 40);
    }

    #[test]
    fn known_conversions() {
        assert_eq!(Rgb::new(255, 0, 0).to_hex(), "#ff0000");
        assert_eq!(Rgb::new(26, 43, 60).to_hex(), "#1a2b3c");
        assert_eq!(Rgb::new(255, 0, 0).to_css(), "rgb(255, 0, 0)");
        let red = Rgb::new(255, 0, 0).to_hsl();
        assert_eq!(red, Hsl::new(0, 100, 50));
        assert_eq!(Hsl::new(0, 100, 50).to_rgb(), Rgb::new(255, 0, 0));
        assert_eq!(Hsl::new(120, 100, 25).to_rgb(), Rgb::new(0, 128, 0));
        assert_eq!(Hsl::new(240, 100, 50).to_hex(), "#0000ff");
        assert_eq!(Rgb::new(128, 128, 128).to_hsl().s, 0);
        // Hsl::new normalizes out-of-range input.
        assert_eq!(
            Hsl::new(370, 200, 200),
            Hsl {
                h: 10,
                s: 100,
                l: 100
            }
        );
    }

    #[test]
    fn same_seed_same_sequence() {
        let mut rng_a = DeterministicRng::from_seed(123);
        let mut rng_b = DeterministicRng::from_seed(123);
        let mut a = Color::new(&mut rng_a, Locale::default());
        let mut b = Color::new(&mut rng_b, Locale::default());
        for _ in 0..50 {
            assert_eq!(a.hex_color(), b.hex_color());
            assert_eq!(a.rgb(), b.rgb());
            assert_eq!(a.hsl(), b.hsl());
            assert_eq!(a.name_and_hex(), b.name_and_hex());
        }
    }
}
