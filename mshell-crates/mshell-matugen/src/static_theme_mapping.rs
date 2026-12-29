use crate::json_struct::{MShell, MatugenTheme};
use crate::static_themes::catppuccin_mocha::catppuccin_mocha;
use crate::static_themes::erguvan::erguvan;
use crate::static_themes::everforest_dark_medium::everforest_dark_medium;
use crate::static_themes::gruvbox_material::gruvbox_material;
use crate::static_themes::horizon::horizon;
use crate::static_themes::iznik::iznik;
use crate::static_themes::kanagawa_wave::kanagawa_wave;
use crate::static_themes::kenp::kenp;
use crate::static_themes::margo::margo;
use crate::static_themes::one_dark::one_dark;
use crate::static_themes::rose_pine::rose_pine;
use crate::static_themes::tokyo_night::tokyo_night;
use mshell_config::schema::themes::Themes;

pub fn static_theme(theme: &Themes, mshell: Option<MShell>) -> Option<MatugenTheme> {
    let mshell = mshell.unwrap_or_default();
    match theme {
        // `Default` is the alias for "margo's default colour scheme",
        // which is now the house theme Kenp — so a profile carrying
        // `theme: Default` lands on Kenp, not on the old brand look.
        // `Margo` still resolves to the original brand palette so it
        // stays selectable. `Wallpaper` stays `None` because it *is*
        // the dynamic-from-wallpaper mode.
        Themes::Default => Some(kenp(mshell)),
        Themes::Wallpaper => None,
        Themes::Kenp => Some(kenp(mshell)),
        Themes::CatppuccinMocha => Some(catppuccin_mocha(mshell)),
        Themes::Erguvan => Some(erguvan(mshell)),
        Themes::EverforestDarkMedium => Some(everforest_dark_medium(mshell)),
        Themes::GruvboxMaterial => Some(gruvbox_material(mshell)),
        Themes::Horizon => Some(horizon(mshell)),
        Themes::KanagawaWave => Some(kanagawa_wave(mshell)),
        Themes::OneDark => Some(one_dark(mshell)),
        Themes::Margo => Some(margo(mshell)),
        Themes::RosePine => Some(rose_pine(mshell)),
        Themes::Iznik => Some(iznik(mshell)),
        Themes::TokyoNight => Some(tokyo_night(mshell)),
    }
}

#[cfg(test)]
mod theme_invariant_tests {
    use super::*;

    /// Parse a `#RRGGBB` string; `None` unless it's exactly `#` + 6 hex digits.
    fn parse_hex(s: &str) -> Option<(u8, u8, u8)> {
        let h = s.strip_prefix('#')?;
        if h.len() != 6 || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        Some((
            u8::from_str_radix(&h[0..2], 16).ok()?,
            u8::from_str_radix(&h[2..4], 16).ok()?,
            u8::from_str_radix(&h[4..6], 16).ok()?,
        ))
    }

    /// WCAG relative luminance of an sRGB colour.
    fn luminance((r, g, b): (u8, u8, u8)) -> f64 {
        let lin = |c: u8| {
            let c = c as f64 / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
    }

    /// WCAG contrast ratio between two colours (1.0 .. 21.0).
    fn contrast(a: (u8, u8, u8), b: (u8, u8, u8)) -> f64 {
        let (la, lb) = (luminance(a), luminance(b));
        let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    /// Collect every `"color": "#..."` value in a serialized theme, so the
    /// check covers base16 + all M3 roles + palettes without listing fields.
    fn collect_colors(v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::Object(map) => {
                for (k, val) in map {
                    if k == "color" {
                        if let serde_json::Value::String(s) = val {
                            out.push(s.clone());
                        }
                    } else {
                        collect_colors(val, out);
                    }
                }
            }
            serde_json::Value::Array(arr) => arr.iter().for_each(|x| collect_colors(x, out)),
            _ => {}
        }
    }

    #[test]
    fn every_static_theme_reaches_the_login_screen() {
        // mlogind publishes `to_css` of the user's theme to the greeter only
        // through `theme_css::sanitize`, which refuses a palette whose login
        // text would be unreadable. A shipped theme it refused would leave
        // the greeter on its default palette instead of the user's theme.
        for theme in Themes::all() {
            let Some(built) = static_theme(theme, None) else {
                continue;
            };
            let css = crate::css_mapping::to_css(&built);
            assert!(
                mlogind_proto::theme_css::sanitize(&css).is_some(),
                "theme {:?} is refused by the greeter sanitiser",
                theme.ident()
            );
        }
    }

    /// `--name` of a `to_css` sheet (or of the compiled-in baseline).
    fn token(css: &str, name: &str) -> String {
        let key = format!("--{name}:");
        let at = css.find(&key).unwrap_or_else(|| panic!("no {key}")) + key.len();
        css[at..].split(';').next().unwrap().trim().to_string()
    }

    #[test]
    fn text_reads_on_every_card_of_every_static_theme() {
        use crate::contrast::{MIN_TEXT, contrast};
        let mut bad = Vec::new();
        for theme in Themes::all() {
            let Some(built) = static_theme(theme, None) else {
                continue;
            };
            let css = crate::css_mapping::to_css(&built);
            let mut check = |text: &str, under: &str| {
                let c = contrast(&token(&css, text), &token(&css, under));
                if c < MIN_TEXT {
                    bad.push(format!("{}: {text} on {under} {c:.1}", theme.ident()));
                }
            };
            for card in ["surface", "surface-container-low", "surface-container"] {
                for text in [
                    "on-surface",
                    "on-surface-variant",
                    "text-muted",
                    "primary",
                    "error-text",
                    "warning",
                    "success",
                ] {
                    check(text, card);
                }
            }
            for text in ["text-muted-raised", "error-text-raised"] {
                check(text, "surface-container-high");
            }
            for fill in [
                "primary",
                "secondary",
                "tertiary",
                "error",
                "primary-container",
                "secondary-container",
                "tertiary-container",
                "error-container",
            ] {
                check(&format!("on-{fill}"), fill);
            }
            // Segments, chips and badges.
            check("text-on-tag", "secondary-container");
        }
        assert!(bad.is_empty(), "below {MIN_TEXT}:\n{}", bad.join("\n"));
    }

    #[test]
    fn text_reads_on_every_tone_of_every_static_theme() {
        // The steps components paint with `tone(role, step)`, at the strength
        // the stylesheet gives them.
        use crate::contrast::{MIN_TEXT, TEXT_TONES, contrast, tint};
        let scss = include_str!("../../mshell-style/scss/01-tokens/_tones.scss");
        let step = |name: &str| {
            let (_, rest) = scss.split_once(&format!("--tone-{name}:")).unwrap();
            let pct = rest.split('%').next().unwrap().trim();
            pct.parse::<f64>().unwrap() / 100.0
        };
        assert_eq!(["hover", "press", "selected"].map(step), TEXT_TONES);
        let mut bad = Vec::new();
        for theme in Themes::all() {
            let Some(built) = static_theme(theme, None) else {
                continue;
            };
            let css = crate::css_mapping::to_css(&built);
            let mut check = |text: &str, role: &str, on: &str, base: &str| {
                let fill = tint(&token(&css, role), &token(&css, base), step(on));
                let c = contrast(&token(&css, text), &fill);
                if c < MIN_TEXT {
                    let theme = theme.ident();
                    bad.push(format!("{theme}: {text} on {role} {on} over {base} {c:.1}"));
                }
            };
            for base in ["surface", "surface-container", "surface-container-high"] {
                for on in ["hover", "press", "selected"] {
                    check("text-on-tone", "primary", on, base);
                    check("text-muted-on-tone", "primary", on, base);
                }
            }
            for fill in ["primary", "secondary", "tertiary", "error"] {
                for on in ["tint", "hover"] {
                    check(&format!("on-{fill}"), &format!("{fill}-lift"), on, fill);
                }
            }
        }
        assert!(bad.is_empty(), "below {MIN_TEXT}:\n{}", bad.join("\n"));
    }

    #[test]
    fn the_first_paint_baseline_is_the_margo_theme() {
        // `_colors.scss` paints until the style manager has loaded a palette.
        // A token that drifts from the default theme is a flash at login.
        let baseline = include_str!("../../mshell-style/scss/01-tokens/_colors.scss");
        let css = crate::css_mapping::to_css(&static_theme(&Themes::Margo, None).unwrap());
        for line in css.lines().filter(|l| l.trim().starts_with("--")) {
            let name = line
                .trim()
                .trim_start_matches("--")
                .split(':')
                .next()
                .unwrap();
            assert_eq!(
                token(baseline, name).to_lowercase(),
                token(&css, name).to_lowercase(),
                "--{name} in _colors.scss is not the Margo theme's"
            );
        }
    }

    #[test]
    fn wallpaper_is_the_only_dynamic_theme() {
        // `Wallpaper` *is* the dynamic matugen mode, so it has no static palette.
        assert!(
            static_theme(&Themes::Wallpaper, None).is_none(),
            "Wallpaper must not map to a static palette",
        );
    }

    #[test]
    fn every_static_theme_produces_a_valid_dark_palette() {
        for theme in Themes::all() {
            if *theme == Themes::Wallpaper {
                continue;
            }
            let built = static_theme(theme, None)
                .unwrap_or_else(|| panic!("theme {:?} produced no MatugenTheme", theme.ident()));

            // Every colour (base16 + M3 roles + palettes) must be a well-formed
            // `#RRGGBB` — a truncated/malformed hex silently renders as black
            // through `ColorEntry::as_rgb`.
            let json = serde_json::to_value(&built).expect("theme serializes");
            let mut colors = Vec::new();
            collect_colors(&json, &mut colors);
            assert!(
                colors.len() >= 16,
                "theme {:?} produced only {} colours",
                theme.ident(),
                colors.len(),
            );
            for c in &colors {
                assert!(
                    parse_hex(c).is_some(),
                    "theme {:?} has a malformed colour {c:?}",
                    theme.ident(),
                );
            }

            // The catalogue is dark-only, and the default foreground must be
            // legible on the surface. 3.0:1 is a lenient legibility floor that
            // still catches a broken (e.g. near-black-on-black) palette.
            assert!(built.is_dark_mode, "theme {:?} must be dark", theme.ident());
            let bg = parse_hex(&built.colors.surface.default.color).unwrap();
            let fg = parse_hex(&built.colors.on_surface.default.color).unwrap();
            let ratio = contrast(bg, fg);
            assert!(
                ratio >= 3.0,
                "theme {:?} surface/on_surface contrast {ratio:.2} is below 3.0:1",
                theme.ident(),
            );
        }
    }
}
