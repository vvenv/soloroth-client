//! pfUI Adapta look tokens (from `pfUI/env/profiles.lua` Adapta + Solo defaults).

/// 1×1 white path the host maps to a solid fill when no texture is set.
pub const WHITE: &str = "Interface\\Buttons\\WHITE8X8";

/// pfUI status-bar texture (Data/patch-M.MPQ → Interface\\AddOns\\soloroth\\img).
pub const BAR_TEX: &str = "Interface\\AddOns\\soloroth\\img\\bar";

/// Soft edge glow for optional panel shadow (same product media patch).
pub const GLOW_TEX: &str = "Interface\\AddOns\\soloroth\\img\\glow2";

/// Border RGB + alpha (Adapta appearance.border.color).
pub const BORDER: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// Gold hover / selection.
pub const HOVER: [f32; 4] = [1.0, 0.82, 0.0, 1.0];

/// Flat panel fill alpha (Adapta appearance.border.background).
pub const PANEL_ALPHA: f32 = 0.75;

/// Panel background RGBA (Adapta teal).
pub const PANEL: [f32; 4] = [0.05, 0.15, 0.15, PANEL_ALPHA];

/// Unit-frame custom fill (Adapta unitframes.customcolor).
pub const UNIT_BG: [f32; 4] = [0.1, 0.2, 0.2, 1.0];

/// Message-log / chat fill (Adapta chat.global.background).
pub const CHAT: [f32; 4] = [0.15, 0.25, 0.25, 0.3];

/// Darker slot well inside a panel (teal-tinted).
pub const SLOT: [f32; 4] = [0.04, 0.1, 0.1, 0.95];

/// Empty action-bar well.
pub const BAR_WELL: [f32; 4] = [0.05, 0.05, 0.05, 0.9];

/// Primary text.
pub const TEXT: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

/// Dim / secondary text.
pub const TEXT_DIM: [f32; 4] = [0.7, 0.7, 0.7, 1.0];

/// Stock paperdoll buffed-stat green (`|cff20ff20`).
pub const STAT_BUFF: [f32; 4] = [0.125, 1.0, 0.125, 1.0];

/// Stock paperdoll debuffed-stat red (`|cffff2020`).
pub const STAT_DEBUFF: [f32; 4] = [1.0, 0.125, 0.125, 1.0];

/// Gold coin text.
pub const GOLD: [f32; 4] = [1.0, 0.84, 0.0, 1.0];

/// Silver coin text.
pub const SILVER: [f32; 4] = [0.78, 0.78, 0.81, 1.0];

/// Copper coin text.
pub const COPPER: [f32; 4] = [0.93, 0.65, 0.37, 1.0];

/// Health bar (friendly / self / Adapta unit frames).
pub const HEALTH: [f32; 4] = [0.0, 0.8, 0.0, 1.0];

/// Hostile overhead / nameplate HP (`0xcf60d0`).
pub const HEALTH_HOSTILE: [f32; 4] = [1.0, 0.0, 0.0, 1.0];

/// Neutral overhead / nameplate HP (`0xcf60e8`).
pub const HEALTH_NEUTRAL: [f32; 4] = [1.0, 1.0, 0.0, 1.0];

/// Overhead HP fill from the unit's reaction toward the player (`0x7cbaa0`:
/// ≤1 red, 2–3 yellow, ≥4 green). `rank` is the internal Reaction scale (1/3/4).
pub fn reaction_health(rank: u8) -> [f32; 4] {
    if rank <= 1 {
        HEALTH_HOSTILE
    } else if rank >= 4 {
        HEALTH
    } else {
        HEALTH_NEUTRAL
    }
}

/// Stock `FACTION_BAR_COLORS` (`ReputationFrame.lua:3`), indexed like Lua
/// `UnitReaction` (1 hated … 8 exalted). Used by `GameTooltip_UnitColor` for NPC
/// tip names — four hues: hated/hostile, unfriendly, neutral, friendly+.
pub fn faction_bar_color(unit_reaction: u8) -> [f32; 4] {
    match unit_reaction {
        1 | 2 => [0.8, 0.3, 0.22, 1.0],
        3 => [0.75, 0.27, 0.0, 1.0],
        4 => [0.9, 0.7, 0.0, 1.0],
        5..=8 => [0.0, 0.6, 0.1, 1.0],
        _ => TEXT,
    }
}

/// Leading `|cffRRGGBB` for tip lines (`panels::tip_line_style`).
pub fn tip_rgb(c: [f32; 4]) -> String {
    let b = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("|cff{:02x}{:02x}{:02x}", b(c[0]), b(c[1]), b(c[2]))
}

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

/// XP bar (README bottom strip: thin bright green over the action cluster).
pub const XP: [f32; 4] = [0.15, 0.85, 0.2, 1.0];

/// Panel title / tip gold (dungeon-hub yellow headers).
pub const TITLE: [f32; 4] = [1.0, 0.82, 0.0, 1.0];

/// Destructive close mark.
pub const CLOSE: [f32; 4] = [0.95, 0.25, 0.2, 1.0];

/// Cast bar.
pub const CAST: [f32; 4] = [1.0, 0.7, 0.0, 1.0];

/// Adapta unitframes border (raw).
pub const UF_BORDER: f32 = 1.0;

/// Adapta appearance.border.actionbars.
pub const ACTION_BORDER: f32 = 4.0;

/// pfUI action-icon crop (`SetTexCoord(.08,.92,.08,.92)`).
pub const ICON_CROP: [f32; 4] = [0.08, 0.92, 0.08, 0.92];

/// 1.12 `GetItemQualityColor` RGB (poor…artifact). Border for common stays black.
const QUALITY_RGB: [[f32; 3]; 7] = [
    [0.616, 0.616, 0.616], // 0 Poor      9d9d9d
    [1.0, 1.0, 1.0],       // 1 Common    ffffff
    [0.118, 1.0, 0.0],     // 2 Uncommon  1eff00
    [0.0, 0.439, 0.867],   // 3 Rare      0070dd
    [0.639, 0.208, 0.933], // 4 Epic      a335ee
    [1.0, 0.502, 0.0],     // 5 Legendary ff8000
    [0.902, 0.8, 0.502],   // 6 Artifact  e6cc80
];

fn quality_rgba(quality: u8) -> [f32; 4] {
    let c = QUALITY_RGB
        .get(quality as usize)
        .unwrap_or(&QUALITY_RGB[1]);
    [c[0], c[1], c[2], 1.0]
}

/// Item quality border (0 poor … 5 legendary). Common uses the panel black edge.
pub fn quality_border(quality: u8) -> [f32; 4] {
    match quality {
        1 => BORDER,
        q if (q as usize) < QUALITY_RGB.len() => quality_rgba(q),
        _ => BORDER,
    }
}

/// Item / tip name colour by quality (same table as the border, white for common).
pub fn quality_text(quality: u8) -> [f32; 4] {
    quality_rgba(quality)
}

/// 1.12 `TradeSkillTypeColor` / `CraftTypeColor` for recipe skill-up bands.
pub fn craft_difficulty(d: crate::snapshot::CraftDifficulty) -> [f32; 4] {
    match d {
        crate::snapshot::CraftDifficulty::Optimal => [1.0, 0.5, 0.25, 1.0], // orange
        crate::snapshot::CraftDifficulty::Medium => [1.0, 1.0, 0.0, 1.0],   // yellow
        crate::snapshot::CraftDifficulty::Easy => [0.25, 0.75, 0.25, 1.0],  // green
        crate::snapshot::CraftDifficulty::Trivial => [0.5, 0.5, 0.5, 1.0],  // gray
    }
}

/// 1.12 class name colour (warrior…druid); white when unknown.
pub fn class_color(class_id: u8) -> [f32; 4] {
    match class_id {
        1 => [0.78, 0.61, 0.43, 1.0], // Warrior
        2 => [0.96, 0.55, 0.73, 1.0], // Paladin
        3 => [0.67, 0.83, 0.45, 1.0], // Hunter
        4 => [1.0, 0.96, 0.41, 1.0],  // Rogue
        5 => [1.0, 1.0, 1.0, 1.0],    // Priest
        7 => [0.0, 0.44, 0.87, 1.0],  // Shaman
        8 => [0.25, 0.78, 0.92, 1.0], // Mage
        9 => [0.53, 0.53, 0.93, 1.0], // Warlock
        11 => [1.0, 0.49, 0.04, 1.0], // Druid
        _ => TEXT,
    }
}

/// Combat edge highlight on unit frames.
pub const COMBAT_BORDER: [f32; 4] = [0.9, 0.2, 0.15, 1.0];

/// Interruptible cast bar tint.
pub const CAST_INTERRUPT: [f32; 4] = [0.9, 0.25, 0.2, 1.0];

/// Mirror timer colours (`MirrorTimerColors` in stock FrameXML).
pub const MIRROR_BREATH: [f32; 4] = [0.0, 0.5, 1.0, 1.0];
pub const MIRROR_FATIGUE: [f32; 4] = [1.0, 0.9, 0.0, 1.0];
pub const MIRROR_FEIGN: [f32; 4] = [1.0, 0.7, 0.0, 1.0];

/// Fill colour for a mirror timer by wire kind (0 fatigue, 1 breath, 2 feign).
pub fn mirror_timer_color(kind: u8) -> [f32; 4] {
    match kind {
        0 => MIRROR_FATIGUE,
        1 => MIRROR_BREATH,
        _ => MIRROR_FEIGN,
    }
}

/// Prefix an icon leaf with `Interface\Icons\` when needed.
pub fn icon(path: &str) -> String {
    if path.starts_with("Interface\\") || path.starts_with("Interface/") {
        path.to_string()
    } else {
        format!("Interface\\Icons\\{path}")
    }
}

/// Stock gossip option pip: `Interface\GossipFrame\<type>GossipIcon` (1.12; auctioneer
/// never shipped art, so it falls back to `gossip`).
pub fn gossip_icon(icon_type: &str) -> String {
    let ty = match icon_type {
        "" | "auctioneer" => "gossip",
        other => other,
    };
    format!("Interface\\GossipFrame\\{ty}GossipIcon")
}
