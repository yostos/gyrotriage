//! Recommendations for the Gyroflow Toolbox plugin (DaVinci Resolve), selected with `--style`.
//!
//! See docs/plugin-recommendation-spec.md.

use clap::ValueEnum;

use crate::recommend::{self, Recommendation};

/// Flight style that biases the recommendation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum FlightStyle {
    /// Aerial/landscape: maximum stability
    Cinematic,
    /// Acrobatic flight: keep the motion and the wide look
    Acro,
    /// Freestyle: balance stability and responsiveness
    Freestyle,
    /// Close-range flight: maximum immersion and field of view
    Proximity,
}

impl std::fmt::Display for FlightStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            FlightStyle::Cinematic => "cinematic",
            FlightStyle::Acro => "acro",
            FlightStyle::Freestyle => "freestyle",
            FlightStyle::Proximity => "proximity",
        })
    }
}

impl FlightStyle {
    /// Multiplier applied to the PSD-based smoothness.
    fn smoothness_factor(self) -> f64 {
        match self {
            FlightStyle::Cinematic => 1.5,
            FlightStyle::Freestyle => 1.0,
            FlightStyle::Acro => 0.6,
            FlightStyle::Proximity => 0.5,
        }
    }

    /// Upper bound for the zoom limit (%).
    fn max_zoom_limit(self) -> f64 {
        match self {
            FlightStyle::Cinematic => 160.0,
            FlightStyle::Freestyle => 140.0,
            FlightStyle::Acro => 120.0,
            FlightStyle::Proximity => 115.0,
        }
    }

    /// Lens correction preset (%).
    fn lens_correction(self) -> f64 {
        match self {
            FlightStyle::Cinematic => 100.0,
            FlightStyle::Freestyle => 50.0,
            FlightStyle::Acro => 20.0,
            FlightStyle::Proximity => 10.0,
        }
    }
}

/// Plugin parameters that depend on the footage or the flight style.
///
/// The remaining plugin parameters are constant for DJI drones and are written
/// directly by the text output.
#[derive(Debug, Clone)]
pub struct PluginRecommendation {
    pub style: FlightStyle,
    pub smoothness: f64,
    pub zoom_limit: f64,
    pub lens_correction: f64,
}

/// Adapt the standalone recommendation to the plugin for the given flight style.
pub fn recommend_for_plugin(
    rec: &Recommendation,
    rms_velocity: f64,
    style: FlightStyle,
) -> PluginRecommendation {
    let smoothness = (rec.smoothness_pct * style.smoothness_factor()).clamp(10.0, 80.0);
    let zoom_limit =
        recommend::raw_zoom_limit(smoothness, rms_velocity).clamp(105.0, style.max_zoom_limit());

    PluginRecommendation {
        style,
        smoothness,
        zoom_limit,
        lens_correction: style.lens_correction(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plugin(smoothness_pct: f64, rms: f64, style: FlightStyle) -> PluginRecommendation {
        let rec = Recommendation {
            smoothness_pct,
            max_smoothness_s: 0.7,
            max_smoothness_at_high_velocity_s: 0.1,
            zoom_limit_pct: 115.0,
            zooming_speed_s: 4.0,
        };
        recommend_for_plugin(&rec, rms, style)
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 0.05, "actual={actual} expected={expected}");
    }

    /// The quick-reference table in docs/plugin-recommendation-spec.md.
    #[test]
    fn test_matches_spec_example_table() {
        for (style, smoothness, zoom, lens) in [
            (FlightStyle::Cinematic, 55.3, 137.4, 100.0),
            (FlightStyle::Freestyle, 36.9, 124.2, 50.0),
            (FlightStyle::Acro, 22.1, 113.7, 20.0),
            (FlightStyle::Proximity, 18.4, 111.1, 10.0),
        ] {
            let p = plugin(36.8875, 14.4, style);
            assert_eq!(p.style, style);
            assert_close(p.smoothness, smoothness);
            assert_close(p.zoom_limit, zoom);
            assert_close(p.lens_correction, lens);
        }
    }

    #[test]
    fn test_smoothness_has_floor_of_10() {
        assert_close(plugin(15.0, 5.0, FlightStyle::Acro).smoothness, 10.0);
        assert_close(plugin(15.0, 5.0, FlightStyle::Proximity).smoothness, 10.0);
    }

    #[test]
    fn test_zoom_limit_never_below_105() {
        assert_close(plugin(15.0, 0.0, FlightStyle::Proximity).zoom_limit, 105.0);
    }

    #[test]
    fn test_zoom_limit_is_capped_per_style() {
        // Extreme shake: every style hits its own cap except cinematic, whose
        // formula tops out at 157.9% (smoothness 75, maximum velocity term).
        assert_close(plugin(50.0, 40.0, FlightStyle::Cinematic).zoom_limit, 157.9);
        assert_close(plugin(50.0, 40.0, FlightStyle::Freestyle).zoom_limit, 140.0);
        assert_close(plugin(50.0, 40.0, FlightStyle::Acro).zoom_limit, 120.0);
        assert_close(plugin(50.0, 40.0, FlightStyle::Proximity).zoom_limit, 115.0);
    }

    #[test]
    fn test_display_matches_cli_value() {
        for style in FlightStyle::value_variants() {
            assert_eq!(style.to_string(), style.to_possible_value().unwrap().get_name());
        }
    }
}
