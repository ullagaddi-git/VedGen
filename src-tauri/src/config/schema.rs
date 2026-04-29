use serde::{Deserialize, Serialize};

pub const CONFIG_VERSION: &str = "1.0";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LoupeXConfig {
    pub version: String,
    pub hotkeys: HotkeysConfig,
    pub appearance: AppearanceConfig,
    pub behavior: BehaviorConfig,
    pub license: LicenseConfig,
    pub meta: MetaConfig,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct HotkeysConfig {
    pub activate: String,
    pub toggle_shape: String,
    pub freeze: String,
    pub zoom_in: String,
    pub zoom_out: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AppearanceConfig {
    pub loupe_shape: LoupeShape,
    pub loupe_size: u32,
    pub zoom_level: f32,
    pub border_color: String,
    pub border_width: u32,
    pub dim_surroundings: bool,
    pub dim_opacity: f32,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LoupeShape {
    Circle,
    Rectangle,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BehaviorConfig {
    pub cursor_relative_position: CursorPosition,
    pub zoom_step: f32,
    pub activate_on_startup: bool,
    pub show_tooltip_on_first_use: bool,
    pub telemetry_opt_in: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CursorPosition {
    CursorCenter,
    TopRight,
    TopLeft,
    BottomRight,
    BottomLeft,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LicenseConfig {
    pub key: Option<String>,
    pub validated_at: Option<u64>,
    pub tier: LicenseTier,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LicenseTier {
    Free,
    Pro,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct MetaConfig {
    pub created_at: u64,
    pub updated_at: u64,
    pub first_activation_shown: bool,
}

fn current_timestamp() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn clamp_f32(v: f32, lo: f32, hi: f32) -> f32 {
    if v.is_nan() {
        lo
    } else if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

fn clamp_u32(v: u32, lo: u32, hi: u32) -> u32 {
    v.clamp(lo, hi)
}

impl LoupeXConfig {
    /// Clamp every numeric field into its valid range. Used on read so that a
    /// hand-edited or future-version config can never produce out-of-range
    /// values at runtime.
    pub fn sanitized(mut self) -> Self {
        self.appearance.loupe_size = clamp_u32(self.appearance.loupe_size, 200, 600);
        self.appearance.zoom_level = clamp_f32(self.appearance.zoom_level, 2.0, 16.0);
        self.appearance.border_width = clamp_u32(self.appearance.border_width, 1, 6);
        self.appearance.dim_opacity = clamp_f32(self.appearance.dim_opacity, 0.0, 0.8);
        self.behavior.zoom_step = clamp_f32(self.behavior.zoom_step, 0.5, 2.0);
        self
    }
}

impl Default for LoupeXConfig {
    fn default() -> Self {
        let now = current_timestamp();
        LoupeXConfig {
            version: CONFIG_VERSION.to_string(),
            hotkeys: HotkeysConfig {
                activate: "ctrl+alt+m".to_string(),
                toggle_shape: "tab".to_string(),
                freeze: "space".to_string(),
                zoom_in: "ctrl+=".to_string(),
                zoom_out: "ctrl+-".to_string(),
            },
            appearance: AppearanceConfig {
                loupe_shape: LoupeShape::Circle,
                loupe_size: 300,
                zoom_level: 4.0,
                border_color: "#0078D4".to_string(),
                border_width: 2,
                dim_surroundings: false,
                dim_opacity: 0.4,
            },
            behavior: BehaviorConfig {
                cursor_relative_position: CursorPosition::CursorCenter,
                zoom_step: 1.0,
                activate_on_startup: false,
                show_tooltip_on_first_use: true,
                telemetry_opt_in: false,
            },
            license: LicenseConfig {
                key: None,
                validated_at: None,
                tier: LicenseTier::Free,
            },
            meta: MetaConfig {
                created_at: now,
                updated_at: now,
                first_activation_shown: false,
            },
        }
    }
}
