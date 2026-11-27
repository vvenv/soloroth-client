//! pfUI-aligned look tokens (from `ui/shared/Tokens.lua`).

/// 1×1 white path the host maps to a solid fill when no texture is set.
pub const WHITE: &str = "Interface\\Buttons\\WHITE8X8";

/// Border RGB + alpha (pfUI default appearance.border.color).
pub const BORDER: [f32; 4] = [0.2, 0.2, 0.2, 1.0];

/// Gold hover / selection.
pub const HOVER: [f32; 4] = [1.0, 0.82, 0.0, 1.0];

/// Flat panel fill alpha on black.
pub const PANEL_ALPHA: f32 = 0.75;

/// Panel background RGBA.
pub const PANEL: [f32; 4] = [0.0, 0.0, 0.0, PANEL_ALPHA];

/// Darker slot well inside a panel.
pub const SLOT: [f32; 4] = [0.08, 0.08, 0.08, 0.95];

/// Primary text.
pub const TEXT: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

/// Dim / secondary text.
pub const TEXT_DIM: [f32; 4] = [0.7, 0.7, 0.7, 1.0];

/// Gold coin text.
pub const GOLD: [f32; 4] = [1.0, 0.84, 0.0, 1.0];

/// Silver coin text.
pub const SILVER: [f32; 4] = [0.78, 0.78, 0.81, 1.0];

/// Copper coin text.
pub const COPPER: [f32; 4] = [0.93, 0.65, 0.37, 1.0];

/// Health bar.
pub const HEALTH: [f32; 4] = [0.0, 0.8, 0.0, 1.0];

/// Mana / power bar (default mana blue).
pub const POWER: [f32; 4] = [0.0, 0.4, 1.0, 1.0];

/// Rage.
pub const RAGE: [f32; 4] = [0.9, 0.1, 0.1, 1.0];

/// Energy.
pub const ENERGY: [f32; 4] = [1.0, 0.85, 0.1, 1.0];

/// Focus (hunter pet).
pub const FOCUS: [f32; 4] = [1.0, 0.5, 0.25, 1.0];

/// Power color by UNIT_FIELD_POWERTYPE.
pub fn power_color(power_type: u8) -> [f32; 4] {
    match power_type {
        1 => RAGE,
        2 => FOCUS,
        3 => ENERGY,
        _ => POWER,
    }
}

/// XP bar.
pub const XP: [f32; 4] = [0.6, 0.0, 0.6, 1.0];

/// Cast bar.
pub const CAST: [f32; 4] = [1.0, 0.7, 0.0, 1.0];

/// Prefix an icon leaf with `Interface\Icons\` when needed.
pub fn icon(path: &str) -> String {
    if path.starts_with("Interface\\") || path.starts_with("Interface/") {
        path.to_string()
    } else {
        format!("Interface\\Icons\\{path}")
    }
}
