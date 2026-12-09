//! The operator's accent color, and the shades of it that pages use in light and dark mode.
//!
//! Shades are worked out in OKLCH, which keeps the hue while changing lightness, so a darker or
//! lighter shade still looks like the operator's color.

use std::fmt;
use std::str::FromStr;

/// Light mode's page background.
const WHITE: Rgb = Rgb([1.0, 1.0, 1.0]);
/// Dark mode's page background, Tailwind's zinc-800.
const ZINC_800: Rgb = Rgb([39.0 / 255.0, 39.0 / 255.0, 42.0 / 255.0]);
/// Text on light buttons, Tailwind's zinc-950.
const ZINC_950: Rgb = Rgb([9.0 / 255.0, 9.0 / 255.0, 11.0 / 255.0]);

/// WCAG's minimum contrast for body text.
const READABLE: f64 = 4.5;
/// The least lightness of the accent in dark mode, so it stands out from the dark background.
const DARK_MODE_LIGHTNESS: f64 = 0.75;

/// A color from `ZEROSHARE_ACCENT`, written as `#rrggbb` or `#rgb`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Accent(Rgb);

/// A color in sRGB, each channel from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Rgb([f64; 3]);

/// A color in OKLCH: lightness from 0 to 1, chroma, and hue in degrees.
#[derive(Debug, Clone, Copy)]
struct Oklch {
    l: f64,
    c: f64,
    h: f64,
}

/// The accent's shades for one mode.
#[derive(Debug, Clone, Copy)]
struct Shades {
    /// Buttons and other filled controls.
    fill: Rgb,
    /// Links and other accent text on the page's background.
    text: Rgb,
    /// Text on a filled control.
    on_fill: Rgb,
}

impl Accent {
    /// CSS that replaces the stylesheet's accent with this color's shades, in light and dark mode.
    pub fn css(&self) -> String {
        let light = self.light();
        let dark = self.dark();

        format!(":root{{{}}}.dark{{{}}}", light.declarations(), dark.declarations())
    }

    /// The color itself on buttons, and a shade dark enough to read as text on white.
    fn light(&self) -> Shades {
        let fill = self.0;
        let text = shade_until_readable(fill.oklch(), WHITE, -0.005);

        Shades {
            fill,
            text,
            on_fill: text_on(fill),
        }
    }

    /// A lighter shade, so it stands out from the dark background, on buttons and as text.
    fn dark(&self) -> Shades {
        let mut color = self.0.oklch();
        color.l = color.l.max(DARK_MODE_LIGHTNESS);
        let fill = shade_until_readable(color, ZINC_800, 0.005);

        Shades {
            fill,
            text: fill,
            on_fill: text_on(fill),
        }
    }
}

impl Shades {
    fn declarations(&self) -> String {
        format!(
            "--color-accent:{};--color-accent-content:{};--color-accent-foreground:{}",
            self.fill, self.text, self.on_fill
        )
    }
}

/// Steps the color's lightness by `step` until it reads against `background`, keeping its hue.
fn shade_until_readable(mut color: Oklch, background: Rgb, step: f64) -> Rgb {
    loop {
        let rgb = color.to_rgb();
        if contrast(rgb, background) >= READABLE || !(0.0..=1.0).contains(&(color.l + step)) {
            return rgb;
        }
        color.l += step;
    }
}

/// White or near-black, whichever is easier to read on `fill`.
fn text_on(fill: Rgb) -> Rgb {
    if contrast(fill, WHITE) >= contrast(fill, ZINC_950) {
        WHITE
    } else {
        ZINC_950
    }
}

/// WCAG's contrast ratio, from 1 for the same color to 21 for black on white.
fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (lighter, darker) = {
        let (a, b) = (a.luminance(), b.luminance());
        if a > b { (a, b) } else { (b, a) }
    };

    (lighter + 0.05) / (darker + 0.05)
}

impl Rgb {
    fn linear(self) -> [f64; 3] {
        self.0.map(|c| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        })
    }

    fn from_linear(linear: [f64; 3]) -> Self {
        Self(linear.map(|c| {
            let c = c.clamp(0.0, 1.0);
            if c <= 0.003_130_8 {
                12.92 * c
            } else {
                1.055 * c.powf(1.0 / 2.4) - 0.055
            }
        }))
    }

    fn luminance(self) -> f64 {
        let [r, g, b] = self.linear();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    fn oklch(self) -> Oklch {
        let [r, g, b] = self.linear();
        let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
        let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
        let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();

        let lightness = 0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s;
        let a = 1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s;
        let b = 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s;

        Oklch {
            l: lightness,
            c: a.hypot(b),
            h: b.atan2(a).to_degrees(),
        }
    }
}

impl Oklch {
    /// The nearest color sRGB can show, lowering chroma until it fits.
    fn to_rgb(self) -> Rgb {
        if let Some(rgb) = self.linear_rgb() {
            return Rgb::from_linear(rgb);
        }
        let (mut low, mut high) = (0.0, self.c);
        for _ in 0..24 {
            let c = (low + high) / 2.0;
            let fits = Oklch { c, ..self }.linear_rgb().is_some();
            if fits { low = c } else { high = c }
        }

        Rgb::from_linear(Oklch { c: low, ..self }.raw_linear_rgb())
    }

    /// The color in linear sRGB, if sRGB can show it.
    fn linear_rgb(self) -> Option<[f64; 3]> {
        let rgb = self.raw_linear_rgb();
        rgb.iter().all(|c| (-1e-4..=1.0 + 1e-4).contains(c)).then_some(rgb)
    }

    fn raw_linear_rgb(self) -> [f64; 3] {
        let (a, b) = (self.c * self.h.to_radians().cos(), self.c * self.h.to_radians().sin());
        let l = (self.l + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
        let m = (self.l - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
        let s = (self.l - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);

        [
            4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
            -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
            -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701 * s,
        ]
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [r, g, b] = self.0.map(|c| (c * 255.0).round() as u8);
        write!(f, "#{r:02x}{g:02x}{b:02x}")
    }
}

/// Why `ZEROSHARE_ACCENT` isn't a color.
#[derive(Debug)]
pub struct ParseAccentError;

impl fmt::Display for ParseAccentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("expected a hex color, such as `#4f46e5` or `#46e`")
    }
}

impl std::error::Error for ParseAccentError {}

impl FromStr for Accent {
    type Err = ParseAccentError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let hex = value.trim().trim_start_matches('#');
        if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(ParseAccentError);
        }
        let channel = |digits: &str| u8::from_str_radix(digits, 16).map(|c| f64::from(c) / 255.0);
        let channels = match hex.len() {
            3 => [0, 1, 2].map(|i| channel(&hex[i..=i].repeat(2))),
            6 => [0, 2, 4].map(|i| channel(&hex[i..i + 2])),
            _ => return Err(ParseAccentError),
        };
        let [r, g, b] = channels;

        let channel = |c: Result<f64, _>| c.map_err(|_| ParseAccentError);

        Ok(Self(Rgb([channel(r)?, channel(g)?, channel(b)?])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accent(hex: &str) -> Accent {
        hex.parse().unwrap()
    }

    #[test]
    fn reads_long_and_short_hex_colors() {
        assert_eq!(accent("#4f46e5").0.to_string(), "#4f46e5");
        assert_eq!(accent("46e").0.to_string(), "#4466ee");
        for invalid in ["", "#12", "#12345g", "indigo", "#ff00ff00"] {
            assert!(invalid.parse::<Accent>().is_err(), "{invalid}");
        }
    }

    #[test]
    fn colors_converted_to_oklch_and_back_stay_the_same() {
        for hex in ["#4f46e5", "#0f766e", "#facc15", "#000000", "#ffffff"] {
            assert_eq!(accent(hex).0.oklch().to_rgb().to_string(), hex);
        }
    }

    #[test]
    fn a_dark_color_is_used_as_it_is_in_light_mode() {
        let light = accent("#4f46e5").light();

        assert_eq!(light.fill.to_string(), "#4f46e5");
        assert_eq!(light.text.to_string(), "#4f46e5");
        assert_eq!(light.on_fill, WHITE);
    }

    #[test]
    fn a_light_color_gets_dark_text_and_a_darker_shade_for_links() {
        let light = accent("#facc15").light();

        assert_eq!(light.fill.to_string(), "#facc15");
        assert_eq!(light.on_fill, ZINC_950);
        assert!(contrast(light.text, WHITE) >= READABLE);
        assert!(
            (light.text.oklch().h - light.fill.oklch().h).abs() < 5.0,
            "keeps the hue"
        );
    }

    #[test]
    fn dark_mode_uses_a_lighter_shade_that_reads_on_the_dark_background() {
        for hex in ["#4f46e5", "#0f766e", "#7f1d1d", "#000000"] {
            let dark = accent(hex).dark();

            assert!(contrast(dark.fill, ZINC_800) >= READABLE, "{hex}: {}", dark.fill);
            assert!(contrast(dark.fill, dark.on_fill) >= READABLE, "{hex}");
        }
    }
}
