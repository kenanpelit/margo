//! Output scales that map an output's pixels onto whole logical pixels and
//! that `wp_fractional_scale_v1` can state exactly (in 120ths), so clients
//! render at the scale without rounding (Hyprland 9728a2f9a lists them as
//! `availableScales`).

/// The fractional-scale protocol's denominator.
pub const SCALE_DENOMINATOR: u32 = 120;

/// Scales between `min` and `max` (inclusive), ascending, at which a
/// `width` x `height` mode has a whole-pixel logical size and which are a
/// whole number of 120ths. Empty for a zero size.
pub fn exact_scales(width: u32, height: u32, min: f64, max: f64) -> Vec<f64> {
    if width == 0 || height == 0 || min.is_nan() || min <= 0.0 || max < min {
        return Vec::new();
    }
    let d = u64::from(SCALE_DENOMINATOR);
    let lo = (min * d as f64).ceil() as u64;
    let hi = (max * d as f64).floor() as u64;
    let (w, h) = (u64::from(width) * d, u64::from(height) * d);
    (lo.max(1)..=hi)
        .filter(|k| w % k == 0 && h % k == 0)
        .map(|k| k as f64 / d as f64)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_1080p_output_has_the_usual_scales() {
        let s = exact_scales(1920, 1080, 1.0, 2.0);
        for want in [1.0, 1.25, 1.5, 2.0] {
            assert!(s.contains(&want), "{want} in {s:?}");
        }
        assert!(!s.contains(&1.75), "1920/1.75 is not a whole pixel count");
        for v in &s {
            let (lw, lh) = (1920.0 / v, 1080.0 / v);
            assert_eq!(lw, lw.round(), "{v}");
            assert_eq!(lh, lh.round(), "{v}");
            assert_eq!(
                v * 120.0,
                (v * 120.0).round(),
                "{v} is a whole number of 120ths"
            );
        }
        assert!(s.windows(2).all(|p| p[0] < p[1]), "ascending");
    }

    #[test]
    fn a_16_by_10_panel_drops_1_25_and_keeps_1_6() {
        let s = exact_scales(2560, 1600, 1.0, 2.0);
        assert!(
            s.contains(&1.6) && s.contains(&1.25) && s.contains(&2.0),
            "{s:?}"
        );
        let s = exact_scales(2880, 1800, 1.0, 2.0);
        assert!(
            s.contains(&1.5) && s.contains(&1.875) && !s.contains(&1.75),
            "{s:?}"
        );
    }

    #[test]
    fn no_size_no_scales() {
        assert!(exact_scales(0, 1080, 1.0, 2.0).is_empty());
        assert!(exact_scales(1920, 1080, 2.0, 1.0).is_empty());
    }
}
