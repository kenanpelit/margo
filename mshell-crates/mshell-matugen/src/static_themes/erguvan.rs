use crate::json_struct::{Base16, Colors, MShell, MatugenTheme, Palettes, color};

/// Erguvan — the Judas trees over the Bosphorus at dusk. Blossom (between the
/// purple and the pink of the Margo theme) is the primary, sea mist the
/// secondary, the evening sky the tertiary; coral is kept for errors.
///
/// Made for long evenings and for eyes with astigmatism, by numbers instead of
/// by taste (OKLCH; the tests below hold them):
///
/// - The accents have nearly one lightness (0.70–0.79; Margo's 0.68–0.88) and a
///   chroma of 0.07–0.14 (Margo's up to 0.21): none jumps out of the page.
/// - Text is a warm grey at about 9.5:1 on the surface: well above the 4.5:1 of
///   small print, below the glare of white on black.
/// - The surface is the ground of the terminal (`#1e1e2e`) with a touch of
///   violet: a window and the panel beside it read as one desk.
/// - Five container tiers in even steps, so a card is told from its panel by
///   its ground alone.
pub fn erguvan(mshell: MShell) -> MatugenTheme {
    const TEXT: &str = "#cac5cf";
    // Words on a filled accent.
    const INK: &str = "#1c1a27";

    MatugenTheme {
        mshell,
        image: String::new(),
        is_dark_mode: true,
        mode: "dark".to_string(),
        base16: Base16 {
            base00: color("#221f2e"),
            base01: color("#2d2a3b"),
            base02: color("#454056"),
            base03: color("#796e8e"),
            base04: color("#afa9b8"),
            base05: color(TEXT),
            base06: color(TEXT),
            base07: color(TEXT),
            base08: color("#e77a81"),
            base09: color("#e4a17c"),
            base0a: color("#dbb87e"),
            base0b: color("#99c999"),
            base0c: color("#85c8cc"),
            base0d: color("#9eade3"),
            base0e: color("#da98d9"),
            base0f: color("#b88472"),
        },
        palettes: Palettes::default(),
        colors: Colors {
            surface: color("#221f2e"),
            on_surface: color(TEXT),
            surface_variant: color("#403b50"),
            on_surface_variant: color("#afa9b8"),
            surface_container_highest: color("#454056"),
            surface_container_high: color("#373347"),
            surface_container: color("#2d2a3b"),
            surface_container_low: color("#272434"),
            surface_container_lowest: color("#1c1a27"),
            inverse_surface: color(TEXT),
            inverse_on_surface: color("#221f2e"),
            surface_tint: color("#da98d9"),
            primary: color("#da98d9"),
            on_primary: color(INK),
            primary_container: color("#443348"),
            on_primary_container: color("#eac7ea"),
            secondary: color("#85c8cc"),
            on_secondary: color(INK),
            secondary_container: color("#273f42"),
            on_secondary_container: color("#b3dee0"),
            tertiary: color("#9eade3"),
            on_tertiary: color(INK),
            tertiary_container: color("#343950"),
            on_tertiary_container: color("#cbd3f3"),
            error: color("#e77a81"),
            on_error: color(INK),
            error_container: color("#562d2f"),
            on_error_container: color("#f9c0c2"),
            outline: color("#796e8e"),
            outline_variant: color("#464156"),
            background: color("#221f2e"),
            on_background: color(TEXT),
            inverse_primary: color("#443348"),
            primary_fixed: color("#da98d9"),
            primary_fixed_dim: color("#da98d9"),
            on_primary_fixed: color(INK),
            on_primary_fixed_variant: color(INK),
            secondary_fixed: color("#85c8cc"),
            secondary_fixed_dim: color("#85c8cc"),
            on_secondary_fixed: color(INK),
            on_secondary_fixed_variant: color(INK),
            tertiary_fixed: color("#9eade3"),
            tertiary_fixed_dim: color("#9eade3"),
            on_tertiary_fixed: color(INK),
            on_tertiary_fixed_variant: color(INK),
            scrim: color("#1c1a27"),
            shadow: color("#1c1a27"),
            source_color: color("#da98d9"),
            surface_bright: color("#544e66"),
            surface_dim: color("#1c1a27"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast::contrast;

    /// Lightness and chroma of `#rrggbb` in OKLCH.
    fn lightness_chroma(hex: &str) -> (f64, f64) {
        let channel = |i: usize| {
            let v = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap()) / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        let (r, g, b) = (channel(1), channel(3), channel(5));
        let l = (0.412_221_47 * r + 0.536_332_54 * g + 0.051_445_99 * b).cbrt();
        let m = (0.211_903_50 * r + 0.680_699_55 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_84 * g + 0.629_978_70 * b).cbrt();
        let a = 1.977_998_50 * l - 2.428_592_21 * m + 0.450_593_71 * s;
        let b = 0.025_904_04 * l + 0.782_771_77 * m - 0.808_675_77 * s;
        (
            0.210_454_26 * l + 0.793_617_79 * m - 0.004_072_05 * s,
            a.hypot(b),
        )
    }

    #[test]
    fn stays_calm() {
        let c = erguvan(MShell::default()).colors;
        let hex = |e: &crate::json_struct::ThemedColor| e.default.color.clone();
        let accents = [&c.primary, &c.secondary, &c.tertiary, &c.error].map(hex);
        for accent in &accents {
            let (lightness, chroma) = lightness_chroma(accent);
            assert!(
                (0.69..0.80).contains(&lightness),
                "{accent} L {lightness:.3}"
            );
            assert!(chroma < 0.14, "{accent} C {chroma:.3}");
        }
        let surface = hex(&c.surface);
        let text = contrast(&hex(&c.on_surface), &surface);
        assert!((8.0..11.0).contains(&text), "text {text:.1}");
        let outline = contrast(&hex(&c.outline), &surface);
        assert!(outline >= 3.0, "window border {outline:.1}");
        // The tiers rise in even steps.
        let tiers = [
            &c.surface_container_lowest,
            &c.surface,
            &c.surface_container_low,
            &c.surface_container,
            &c.surface_container_high,
            &c.surface_container_highest,
        ]
        .map(|e| lightness_chroma(&hex(e)).0);
        for step in tiers.windows(2) {
            let rise = step[1] - step[0];
            assert!((0.015..0.06).contains(&rise), "{tiers:.3?}");
        }
    }
}
