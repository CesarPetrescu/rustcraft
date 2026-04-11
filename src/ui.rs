use crate::block::BlockFace;
use crate::item::ItemType;
use crate::renderer::UiVertex;
use crate::texture::atlas_uv_bounds;

// ── Coordinate types ───────────────────────────────────────────────

pub type Point2 = (f32, f32);
pub type Rect = (Point2, Point2);

// ── Theme ──────────────────────────────────────────────────────────

/// Centralized color palette for the entire UI.
/// Every draw function references these constants instead of inline literals.
pub mod theme {
    // ── Overlay backgrounds ────────────────────────────────────────
    pub const OVERLAY_DIM: [f32; 4] = [0.01, 0.02, 0.05, 0.68];
    pub const OVERLAY_DIM_DARK: [f32; 4] = [0.0, 0.0, 0.0, 0.72];
    pub const OVERLAY_DIM_LIGHT: [f32; 4] = [0.01, 0.02, 0.05, 0.60];

    // ── Panel (primary container) ──────────────────────────────────
    pub const PANEL_BORDER: [f32; 4] = [0.12, 0.14, 0.20, 0.98];
    pub const PANEL_FILL: [f32; 4] = [0.08, 0.09, 0.14, 0.94];
    pub const PANEL_HIGHLIGHT: [f32; 4] = [0.36, 0.54, 0.88, 0.30];

    // ── Section (sub-container inside a panel) ─────────────────────
    pub const SECTION_BORDER: [f32; 4] = [0.14, 0.16, 0.22, 0.92];
    pub const SECTION_FILL: [f32; 4] = [0.11, 0.12, 0.18, 0.92];
    pub const SECTION_HIGHLIGHT: [f32; 4] = [0.24, 0.38, 0.62, 0.34];

    // ── Header bar ─────────────────────────────────────────────────
    pub const HEADER_BG: [f32; 4] = [0.18, 0.20, 0.28, 0.96];

    // ── Slots ──────────────────────────────────────────────────────
    pub const SLOT_BORDER: [f32; 4] = [0.08, 0.09, 0.13, 0.96];
    pub const SLOT_DEFAULT: [f32; 4] = [0.18, 0.20, 0.28, 0.82];
    pub const SLOT_SELECTED: [f32; 4] = [0.34, 0.42, 0.60, 0.94];
    pub const SLOT_HOVER: [f32; 4] = [0.30, 0.34, 0.46, 0.90];
    pub const SLOT_CURSOR: [f32; 4] = [0.40, 0.46, 0.65, 0.94];
    pub const SLOT_DRAG_SOURCE: [f32; 4] = [0.56, 0.34, 0.34, 0.92];
    pub const SLOT_DRAG_TARGET: [f32; 4] = [0.56, 0.42, 0.32, 0.92];
    pub const SLOT_SWAP: [f32; 4] = [0.90, 0.56, 0.32, 0.88];
    pub const SLOT_EMPTY_ICON: [f32; 4] = [0.08, 0.09, 0.12, 0.55];

    // ── Selection indicator ────────────────────────────────────────
    pub const SELECTION_INDICATOR: [f32; 4] = [0.38, 0.62, 0.92, 0.90];

    // ── Text colors ────────────────────────────────────────────────
    pub const TEXT_HEADING: [f32; 4] = [0.95, 0.98, 1.00, 1.0];
    pub const TEXT_SUBHEADING: [f32; 4] = [0.90, 0.93, 1.00, 1.0];
    pub const TEXT_BODY: [f32; 4] = [0.78, 0.82, 0.94, 1.0];
    pub const TEXT_MUTED: [f32; 4] = [0.72, 0.78, 0.92, 1.0];
    pub const TEXT_DIM: [f32; 4] = [0.65, 0.70, 0.82, 1.0];
    pub const TEXT_ACCENT: [f32; 4] = [0.86, 0.90, 1.00, 1.0];
    pub const TEXT_SLOT_LABEL: [f32; 4] = [0.72, 0.76, 0.95, 1.0];
    pub const TEXT_HOTBAR_LABEL: [f32; 4] = [0.70, 0.76, 0.92, 1.0];
    pub const TEXT_HOTBAR_TITLE: [f32; 4] = [0.86, 0.90, 1.00, 0.95];

    // ── Slider ─────────────────────────────────────────────────────
    pub const SLIDER_TRACK: [f32; 4] = [0.16, 0.18, 0.26, 0.90];
    pub const SLIDER_FILL: [f32; 4] = [0.36, 0.54, 0.88, 0.95];
    pub const SLIDER_HANDLE: [f32; 4] = [0.72, 0.78, 0.94, 1.0];
    pub const SLIDER_HANDLE_FOCUSED: [f32; 4] = [0.95, 0.98, 1.00, 1.0];

    // ── Menu item ──────────────────────────────────────────────────
    pub const MENU_BORDER: [f32; 4] = [0.14, 0.16, 0.23, 0.92];
    pub const MENU_FILL: [f32; 4] = [0.11, 0.13, 0.20, 0.90];
    pub const MENU_HIGHLIGHT: [f32; 4] = [0.32, 0.50, 0.84, 0.34];

    // ── Tab ────────────────────────────────────────────────────────
    pub const TAB_BORDER: [f32; 4] = [0.10, 0.11, 0.17, 0.94];
    pub const TAB_ACTIVE: [f32; 4] = [0.32, 0.50, 0.84, 0.92];
    pub const TAB_INACTIVE: [f32; 4] = [0.16, 0.19, 0.26, 0.90];

    // ── Filter chip ────────────────────────────────────────────────
    pub const CHIP_DEFAULT: [f32; 4] = [0.18, 0.20, 0.28, 0.80];
    pub const CHIP_ACTIVE: [f32; 4] = [0.36, 0.46, 0.68, 0.92];
    pub const CHIP_HOVER: [f32; 4] = [0.28, 0.32, 0.46, 0.88];
    pub const CHIP_BORDER: [f32; 4] = [0.12, 0.13, 0.19, 0.00];

    // ── Search field ───────────────────────────────────────────────
    pub const SEARCH_BORDER: [f32; 4] = [0.12, 0.13, 0.19, 0.96];
    pub const SEARCH_DEFAULT: [f32; 4] = [0.17, 0.19, 0.25, 0.96];
    pub const SEARCH_ACTIVE: [f32; 4] = [0.26, 0.30, 0.42, 0.96];
    pub const SEARCH_HOVER: [f32; 4] = [0.22, 0.24, 0.34, 0.94];

    // ── Shadow ─────────────────────────────────────────────────────
    pub const SHADOW: [f32; 4] = [0.0, 0.0, 0.0, 0.40];

    // ── Durability bar ─────────────────────────────────────────────
    pub const DURABILITY_BG: [f32; 4] = [0.10, 0.10, 0.10, 0.80];

    // ── Crosshair ──────────────────────────────────────────────────
    pub const CROSSHAIR: [f32; 4] = [1.0, 1.0, 1.0, 0.78];
    pub const CROSSHAIR_DOT: [f32; 4] = [1.0, 1.0, 1.0, 0.90];

    // ── Config overlay ─────────────────────────────────────────────
    pub const CONFIG_BORDER: [f32; 4] = [0.10, 0.12, 0.18, 0.90];
    pub const CONFIG_FILL: [f32; 4] = [0.06, 0.07, 0.10, 0.95];
    pub const CONFIG_HIGHLIGHT: [f32; 4] = [0.28, 0.42, 0.85, 0.25];

    // ── Item icon tint modifiers ───────────────────────────────────
    pub const ICON_TINT_DEFAULT: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
    pub const ICON_TINT_SELECTED: [f32; 4] = [1.0, 0.96, 0.86, 1.0];
    pub const ICON_TINT_HOVER: [f32; 4] = [1.0, 0.98, 0.92, 1.0];

    /// Compute the durability bar color from a 0.0–1.0 ratio.
    pub fn durability_color(ratio: f32) -> [f32; 4] {
        if ratio > 0.5 {
            let t = (ratio - 0.5) * 2.0;
            [0.2 + (1.0 - t) * 0.8, 0.8, 0.2, 1.0]
        } else {
            let t = ratio * 2.0;
            [1.0, t * 0.8, 0.1, 1.0]
        }
    }

    /// Brighten an RGBA color by a factor (preserving alpha).
    pub fn brighten(color: [f32; 4], factor: f32) -> [f32; 4] {
        [
            (color[0] * factor).min(1.0),
            (color[1] * factor).min(1.0),
            (color[2] * factor).min(1.0),
            color[3],
        ]
    }

    /// Set alpha on an existing color.
    pub fn with_alpha(color: [f32; 4], alpha: f32) -> [f32; 4] {
        [color[0], color[1], color[2], alpha]
    }
}

// ── Layout constants ───────────────────────────────────────────────

pub const UI_REFERENCE_ASPECT: f32 = 16.0 / 9.0;

pub const INVENTORY_COLS: usize = 3;
pub const INVENTORY_ROWS: usize = 3;
pub const INVENTORY_SLOT_COUNT: usize = INVENTORY_COLS * INVENTORY_ROWS;
pub const INVENTORY_SLOT_SIZE: f32 = 0.072;
pub const INVENTORY_SLOT_GAP: f32 = 0.018;
pub const INVENTORY_START_X: f32 = 0.22;
pub const INVENTORY_START_Y: f32 = 0.34;
pub const INVENTORY_ICON_PAD: f32 = 0.006;

pub const PALETTE_COLS: usize = 6;
pub const PALETTE_SLOT_SIZE: f32 = 0.048;
pub const PALETTE_SLOT_GAP: f32 = 0.016;
pub const PALETTE_ICON_PAD: f32 = 0.006;

pub const DRAG_ICON_SIZE: f32 = 0.05;

pub const FILTER_CHIP_HEIGHT: f32 = 0.034;
pub const FILTER_CHIP_GAP: f32 = 0.012;
pub const FILTER_AREA_PADDING_X: f32 = 0.02;
pub const FILTER_AREA_PADDING_Y: f32 = 0.02;

pub const SEARCH_FIELD_HEIGHT: f32 = 0.038;
pub const SEARCH_FIELD_PADDING: f32 = 0.012;

// ── Helpers ────────────────────────────────────────────────────────

/// Convert a vertical dimension to horizontal based on 16:9 reference.
pub fn ui_width(value: f32) -> f32 {
    value / UI_REFERENCE_ASPECT
}

pub fn point_in_rect(point: Point2, rect: Rect) -> bool {
    point.0 >= (rect.0).0
        && point.0 <= (rect.1).0
        && point.1 >= (rect.0).1
        && point.1 <= (rect.1).1
}

// ── UiScaler ───────────────────────────────────────────────────────

#[derive(Clone, Copy)]
pub struct UiScaler {
    safe_width: f32,
    safe_height: f32,
    offset_x: f32,
    offset_y: f32,
}

impl UiScaler {
    pub fn new(aspect: f32) -> Self {
        let aspect = if aspect.is_normal() && aspect > 0.0 {
            aspect
        } else {
            UI_REFERENCE_ASPECT
        };

        let (safe_width, safe_height) = if aspect >= UI_REFERENCE_ASPECT {
            (UI_REFERENCE_ASPECT / aspect, 1.0)
        } else {
            (1.0, aspect / UI_REFERENCE_ASPECT)
        };

        let offset_x = (1.0 - safe_width) * 0.5;
        let offset_y = (1.0 - safe_height) * 0.5;

        Self {
            safe_width,
            safe_height,
            offset_x,
            offset_y,
        }
    }

    pub fn project(&self, point: Point2) -> Point2 {
        (
            point.0 * self.safe_width + self.offset_x,
            point.1 * self.safe_height + self.offset_y,
        )
    }

    pub fn project_rect(&self, min: Point2, max: Point2) -> Option<(Point2, Point2)> {
        let min_x = min.0.min(max.0);
        let min_y = min.1.min(max.1);
        let max_x = max.0.max(min.0);
        let max_y = max.1.max(min.1);

        let mapped_min = self.project((min_x, min_y));
        let mapped_max = self.project((max_x, max_y));

        let clamped_min = (mapped_min.0.clamp(0.0, 1.0), mapped_min.1.clamp(0.0, 1.0));
        let clamped_max = (mapped_max.0.clamp(0.0, 1.0), mapped_max.1.clamp(0.0, 1.0));

        if clamped_max.0 <= clamped_min.0 || clamped_max.1 <= clamped_min.1 {
            return None;
        }

        Some((clamped_min, clamped_max))
    }

    pub fn unproject(&self, point: Point2) -> Point2 {
        let x = if self.safe_width > f32::EPSILON {
            ((point.0 - self.offset_x) / self.safe_width).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let y = if self.safe_height > f32::EPSILON {
            ((point.1 - self.offset_y) / self.safe_height).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (x, y)
    }
}

// ── Font ───────────────────────────────────────────────────────────

pub const FONT_WIDTH: usize = 5;
pub const FONT_HEIGHT: usize = 7;

pub fn glyph_for_char(ch: char) -> Option<[u8; FONT_HEIGHT]> {
    match ch {
        'A' => Some([0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001]),
        'B' => Some([0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110]),
        'C' => Some([0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110]),
        'D' => Some([0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110]),
        'E' => Some([0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111]),
        'F' => Some([0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000]),
        'G' => Some([0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110]),
        'H' => Some([0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001]),
        'I' => Some([0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110]),
        'J' => Some([0b00001, 0b00001, 0b00001, 0b00001, 0b10001, 0b10001, 0b01110]),
        'K' => Some([0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001]),
        'L' => Some([0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111]),
        'M' => Some([0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001]),
        'N' => Some([0b10001, 0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001]),
        'O' => Some([0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110]),
        'P' => Some([0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000]),
        'Q' => Some([0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101]),
        'R' => Some([0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001]),
        'S' => Some([0b01110, 0b10001, 0b10000, 0b01110, 0b00001, 0b10001, 0b01110]),
        'T' => Some([0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100]),
        'U' => Some([0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110]),
        'V' => Some([0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100]),
        'W' => Some([0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010]),
        'X' => Some([0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001]),
        'Y' => Some([0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100]),
        'Z' => Some([0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111]),
        '0' => Some([0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110]),
        '1' => Some([0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110]),
        '2' => Some([0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111]),
        '3' => Some([0b01110, 0b10001, 0b00001, 0b00110, 0b00001, 0b10001, 0b01110]),
        '4' => Some([0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010]),
        '5' => Some([0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110]),
        '6' => Some([0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110]),
        '7' => Some([0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000]),
        '8' => Some([0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110]),
        '9' => Some([0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100]),
        '-' => Some([0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000]),
        '.' => Some([0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00100]),
        ':' => Some([0b00000, 0b00100, 0b00000, 0b00000, 0b00000, 0b00100, 0b00000]),
        '/' => Some([0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b00000, 0b00000]),
        '(' => Some([0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010]),
        ')' => Some([0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000]),
        '%' => Some([0b11001, 0b11010, 0b00100, 0b01000, 0b10110, 0b00110, 0b00000]),
        '!' => Some([0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100]),
        ',' => Some([0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b01000]),
        '\'' => Some([0b00100, 0b00100, 0b01000, 0b00000, 0b00000, 0b00000, 0b00000]),
        '"' => Some([0b01010, 0b01010, 0b00100, 0b00000, 0b00000, 0b00000, 0b00000]),
        '?' => Some([0b01110, 0b10001, 0b00010, 0b00100, 0b00100, 0b00000, 0b00100]),
        '|' => Some([0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100]),
        '+' => Some([0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000]),
        '=' => Some([0b00000, 0b00000, 0b11111, 0b00000, 0b11111, 0b00000, 0b00000]),
        '<' => Some([0b00010, 0b00100, 0b01000, 0b10000, 0b01000, 0b00100, 0b00010]),
        '>' => Some([0b01000, 0b00100, 0b00010, 0b00001, 0b00010, 0b00100, 0b01000]),
        '#' => Some([0b01010, 0b01010, 0b11111, 0b01010, 0b11111, 0b01010, 0b01010]),
        '[' => Some([0b01110, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b01110]),
        ']' => Some([0b01110, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b01110]),
        _ => None,
    }
}

// ── UiGeometry (draw buffer) ───────────────────────────────────────

pub struct UiGeometry {
    pub scaler: UiScaler,
    pub vertices: Vec<UiVertex>,
    pub indices: Vec<u16>,
}

impl UiGeometry {
    pub fn new(scaler: UiScaler) -> Self {
        Self {
            scaler,
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }

    // ── Primitives ─────────────────────────────────────────────────

    pub fn add_rect(&mut self, min: Point2, max: Point2, color: [f32; 4]) {
        self.add_rect_internal(min, max, color, None, true);
    }

    pub fn add_rect_fullscreen(&mut self, min: Point2, max: Point2, color: [f32; 4]) {
        self.add_rect_internal(min, max, color, None, false);
    }

    pub fn add_rect_textured(
        &mut self,
        min: Point2,
        max: Point2,
        tile: (u32, u32),
        tint: [f32; 4],
    ) {
        let uv = atlas_uv_bounds(tile.0, tile.1);
        self.add_rect_internal(min, max, tint, Some(uv), true);
    }

    pub fn add_panel(
        &mut self,
        min: Point2,
        max: Point2,
        border_color: [f32; 4],
        fill_color: [f32; 4],
        highlight_color: Option<[f32; 4]>,
    ) {
        self.add_rect(min, max, border_color);
        let inset = 0.004;
        let inner_min = (min.0 + inset, min.1 + inset);
        let inner_max = (max.0 - inset, max.1 - inset);
        if inner_max.0 <= inner_min.0 || inner_max.1 <= inner_min.1 {
            return;
        }
        self.add_rect(inner_min, inner_max, fill_color);

        if let Some(color) = highlight_color {
            let highlight_height = ((max.1 - min.1) * 0.18).clamp(0.004, max.1 - min.1);
            let top_max = (
                inner_max.0,
                (inner_min.1 + highlight_height).min(inner_max.1),
            );
            self.add_rect(inner_min, top_max, color);
        }
    }

    pub fn add_text(&mut self, origin: Point2, height: f32, color: [f32; 4], text: &str) {
        if height <= 0.0 {
            return;
        }
        let scale = height / FONT_HEIGHT as f32;
        let char_width = FONT_WIDTH as f32 * scale;
        let spacing = scale * 0.4;
        let line_height = height + scale * 1.6;

        let mut cursor_x = origin.0;
        let mut cursor_y = origin.1;

        for ch in text.chars() {
            if ch == '\n' {
                cursor_x = origin.0;
                cursor_y += line_height;
                continue;
            }
            if ch == ' ' {
                cursor_x += char_width + spacing;
                continue;
            }
            let upper = ch.to_ascii_uppercase();
            if let Some(pattern) = glyph_for_char(upper) {
                for (row, bits) in pattern.iter().enumerate() {
                    for col in 0..FONT_WIDTH {
                        if (bits >> (FONT_WIDTH - 1 - col)) & 1 == 1 {
                            let min = (
                                cursor_x + col as f32 * scale,
                                cursor_y + row as f32 * scale,
                            );
                            let max = (min.0 + scale, min.1 + scale);
                            self.add_rect(min, max, color);
                        }
                    }
                }
                cursor_x += char_width + spacing;
            } else {
                cursor_x += char_width + spacing;
            }
            if cursor_x > 1.2 {
                cursor_x = origin.0;
                cursor_y += line_height;
            }
        }
    }

    pub fn add_wrapped_text(
        &mut self,
        origin: Point2,
        height: f32,
        max_width: f32,
        color: [f32; 4],
        text: &str,
    ) -> f32 {
        if height <= 0.0 || max_width <= 0.0 {
            return origin.1;
        }
        let content = text.trim();
        if content.is_empty() {
            return origin.1;
        }

        let scale = height / FONT_HEIGHT as f32;
        let char_width = FONT_WIDTH as f32 * scale;
        let spacing = scale * 0.4;
        let char_step = char_width + spacing;
        let line_height = height + scale * 1.6;

        let mut lines: Vec<String> = Vec::new();
        let mut current_line = String::new();
        let mut current_width = 0.0;

        let flush_line = |lines: &mut Vec<String>, line: &mut String, width: &mut f32| {
            if !line.is_empty() {
                lines.push(std::mem::take(line));
                *width = 0.0;
            }
        };

        for word in content.split_whitespace() {
            let word_width = word.chars().count() as f32 * char_step;
            if !current_line.is_empty() && current_width + char_step + word_width > max_width {
                flush_line(&mut lines, &mut current_line, &mut current_width);
            }

            if !current_line.is_empty() {
                current_line.push(' ');
                current_width += char_step;
            }

            if word_width > max_width {
                for ch in word.chars() {
                    if !current_line.is_empty() && current_width + char_step > max_width {
                        flush_line(&mut lines, &mut current_line, &mut current_width);
                    }
                    current_line.push(ch);
                    current_width += char_step;
                }
            } else {
                current_line.push_str(word);
                current_width += word_width;
            }
        }

        flush_line(&mut lines, &mut current_line, &mut current_width);

        if lines.is_empty() {
            return origin.1;
        }

        let mut y = origin.1;
        for line in lines {
            self.add_text((origin.0, y), height, color, &line);
            y += line_height;
        }
        y
    }

    // ── Composite widgets ──────────────────────────────────────────

    /// Draw an item icon (block, tool, or material) with the correct texture.
    pub fn draw_item_icon(&mut self, min: Point2, max: Point2, item: &ItemType, tint: [f32; 4]) {
        match item {
            ItemType::Block(block) => {
                self.add_rect_textured(min, max, block.atlas_coords(BlockFace::Top), tint);
            }
            ItemType::Tool(tool, _) => {
                let mut tool_tint = tool.material_tint();
                tool_tint[0] *= tint[0];
                tool_tint[1] *= tint[1];
                tool_tint[2] *= tint[2];
                tool_tint[3] *= tint[3];
                self.add_rect_textured(min, max, tool.atlas_tile(), tool_tint);
            }
            ItemType::Material(material) => {
                self.add_rect_textured(min, max, material.atlas_tile(), tint);
            }
        }
    }

    /// Draw an overlay panel: fullscreen dim + drop shadow + panel.
    pub fn draw_overlay_panel(
        &mut self,
        min: Point2,
        max: Point2,
        dim_color: [f32; 4],
        border: [f32; 4],
        fill: [f32; 4],
        highlight: Option<[f32; 4]>,
    ) {
        self.add_rect_fullscreen((0.0, 0.0), (1.0, 1.0), dim_color);
        let shadow_offset = ui_width(0.014);
        self.add_rect(
            (min.0 + shadow_offset, min.1 + 0.02),
            (max.0 + shadow_offset, max.1 + 0.02),
            theme::SHADOW,
        );
        self.add_panel(min, max, border, fill, highlight);
    }

    /// Draw a header bar with title and optional subtitle.
    pub fn draw_header(
        &mut self,
        panel_min: Point2,
        panel_max: Point2,
        title: &str,
        subtitle: Option<&str>,
    ) -> Point2 {
        let header_min = (panel_min.0 + ui_width(0.03), panel_min.1 + 0.032);
        let header_max = (panel_max.0 - ui_width(0.03), header_min.1 + 0.08);
        self.add_rect(header_min, header_max, theme::HEADER_BG);
        self.add_text(
            (header_min.0 + ui_width(0.012), header_min.1 + 0.018),
            0.028,
            theme::TEXT_HEADING,
            title,
        );
        if let Some(sub) = subtitle {
            self.add_text(
                (header_min.0 + ui_width(0.012), header_max.1 + 0.016),
                0.013,
                theme::TEXT_BODY,
                sub,
            );
        }
        header_max
    }

    /// Draw a section sub-panel with title and optional description.
    pub fn draw_section(
        &mut self,
        min: Point2,
        max: Point2,
        title: &str,
        description: Option<&str>,
    ) {
        self.add_panel(min, max, theme::SECTION_BORDER, theme::SECTION_FILL, Some(theme::SECTION_HIGHLIGHT));
        self.add_text(
            (min.0 + ui_width(0.02), min.1 + 0.02),
            0.016,
            theme::TEXT_SUBHEADING,
            title,
        );
        if let Some(desc) = description {
            self.add_text(
                (min.0 + ui_width(0.02), min.1 + 0.048),
                0.012,
                theme::TEXT_BODY,
                desc,
            );
        }
    }

    /// Draw a slider with label, value display, track, fill, and handle.
    /// Returns the track rect for hit-testing and the y-position after the slider.
    pub fn draw_slider(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        right_edge: f32,
        label: &str,
        value: &str,
        ratio: f32,
        focused: bool,
    ) -> (Rect, f32) {
        let label_color = if focused {
            theme::TEXT_HEADING
        } else {
            theme::TEXT_BODY
        };
        self.add_text((x, y), 0.014, label_color, label);
        self.add_text(
            (right_edge - ui_width(0.09), y),
            0.014,
            theme::TEXT_ACCENT,
            value,
        );
        let cursor_y = y + 0.024;

        let slider_height = 0.012;
        let track_min = (x, cursor_y);
        let track_max = (x + width, cursor_y + slider_height);
        self.add_rect(track_min, track_max, theme::SLIDER_TRACK);

        let fill_max_x = track_min.0 + width * ratio;
        self.add_rect(track_min, (fill_max_x, track_max.1), theme::SLIDER_FILL);

        let handle_width = ui_width(0.01);
        let handle_min_x =
            (fill_max_x - handle_width * 0.5).clamp(track_min.0, track_max.0 - handle_width);
        let handle_color = if focused {
            theme::SLIDER_HANDLE_FOCUSED
        } else {
            theme::SLIDER_HANDLE
        };
        self.add_rect(
            (handle_min_x, track_min.1 - 0.005),
            (handle_min_x + handle_width, track_max.1 + 0.005),
            handle_color,
        );

        ((track_min, track_max), cursor_y + slider_height + 0.04)
    }

    /// Draw a menu item (titled card with description text).
    pub fn draw_menu_item(&mut self, min: Point2, max: Point2, title: &str, detail: &str) {
        self.add_panel(min, max, theme::MENU_BORDER, theme::MENU_FILL, Some(theme::MENU_HIGHLIGHT));
        self.add_text(
            (min.0 + ui_width(0.02), min.1 + 0.017),
            0.018,
            theme::TEXT_HEADING,
            title,
        );
        self.add_text(
            (min.0 + ui_width(0.02), min.1 + 0.049),
            0.013,
            theme::TEXT_BODY,
            detail,
        );
    }

    /// Draw a tab bar item. Returns the tab's right edge x-coordinate.
    pub fn draw_tab(
        &mut self,
        x: f32,
        y: f32,
        height: f32,
        label: &str,
        active: bool,
    ) -> f32 {
        let tab_width = ui_width(0.09) + label.len() as f32 * ui_width(0.01);
        let tab_min = (x, y);
        let tab_max = (x + tab_width, y + height);
        let fill = if active { theme::TAB_ACTIVE } else { theme::TAB_INACTIVE };
        self.add_panel(tab_min, tab_max, theme::TAB_BORDER, fill, None);
        let text_color = if active { theme::TEXT_HEADING } else { theme::TEXT_BODY };
        self.add_text(
            (tab_min.0 + ui_width(0.014), tab_min.1 + 0.016),
            0.014,
            text_color,
            label,
        );
        x + tab_width + ui_width(0.018)
    }

    /// Draw a durability bar for a tool.
    pub fn draw_durability_bar(&mut self, left: f32, right: f32, y: f32, ratio: f32) {
        let bar_height = 0.005;
        self.add_rect(
            (left, y),
            (right, y + bar_height),
            theme::DURABILITY_BG,
        );
        let fill_right = left + (right - left) * ratio;
        if fill_right > left {
            self.add_rect(
                (left, y),
                (fill_right, y + bar_height),
                theme::durability_color(ratio),
            );
        }
    }

    /// Draw the crosshair at the given center point.
    pub fn draw_crosshair(&mut self, center: Point2) {
        let thickness = 0.0045;
        let half = thickness * 0.5;
        let half_x = ui_width(half);
        let gap = 0.014;
        let gap_x = ui_width(gap);
        let arm = 0.03;
        let arm_x = ui_width(arm);

        // Top arm
        self.add_rect(
            (center.0 - half_x, center.1 - gap - arm),
            (center.0 + half_x, center.1 - gap),
            theme::CROSSHAIR,
        );
        // Bottom arm
        self.add_rect(
            (center.0 - half_x, center.1 + gap),
            (center.0 + half_x, center.1 + gap + arm),
            theme::CROSSHAIR,
        );
        // Left arm
        self.add_rect(
            (center.0 - gap_x - arm_x, center.1 - half),
            (center.0 - gap_x, center.1 + half),
            theme::CROSSHAIR,
        );
        // Right arm
        self.add_rect(
            (center.0 + gap_x, center.1 - half),
            (center.0 + gap_x + arm_x, center.1 + half),
            theme::CROSSHAIR,
        );
        // Center dot
        let dot = 0.006;
        let dot_half = dot * 0.5;
        let dot_half_x = ui_width(dot_half);
        self.add_rect(
            (center.0 - dot_half_x, center.1 - dot_half),
            (center.0 + dot_half_x, center.1 + dot_half),
            theme::CROSSHAIR_DOT,
        );
    }

    /// Draw a footer instruction line.
    pub fn draw_instructions(&mut self, panel_min: Point2, panel_max: Point2, text: &str) {
        let width = (panel_max.0 - panel_min.0 - ui_width(0.08)).max(0.05);
        self.add_wrapped_text(
            (panel_min.0 + ui_width(0.04), panel_max.1 - 0.075),
            0.012,
            width,
            theme::TEXT_MUTED,
            text,
        );
    }

    // ── Internal ───────────────────────────────────────────────────

    fn add_rect_internal(
        &mut self,
        min: Point2,
        max: Point2,
        color: [f32; 4],
        uv_bounds: Option<(f32, f32, f32, f32)>,
        scaled: bool,
    ) {
        let mapped = if scaled {
            self.scaler.project_rect(min, max)
        } else {
            let min_x = min.0.min(max.0).clamp(0.0, 1.0);
            let min_y = min.1.min(max.1).clamp(0.0, 1.0);
            let max_x = max.0.max(min.0).clamp(0.0, 1.0);
            let max_y = max.1.max(min.1).clamp(0.0, 1.0);
            if max_x <= min_x || max_y <= min_y {
                return;
            }
            Some(((min_x, min_y), (max_x, max_y)))
        };

        let Some((proj_min, proj_max)) = mapped else {
            return;
        };

        let x0 = proj_min.0 * 2.0 - 1.0;
        let x1 = proj_max.0 * 2.0 - 1.0;
        let y0 = 1.0 - proj_min.1 * 2.0;
        let y1 = 1.0 - proj_max.1 * 2.0;

        let base = self.vertices.len();
        if base > (u16::MAX as usize) - 4 {
            return;
        }
        let base_index = base as u16;

        let positions = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];

        let (uvs, mode) = if let Some((u_min, u_max, v_min, v_max)) = uv_bounds {
            (
                [
                    [u_min, v_min],
                    [u_max, v_min],
                    [u_max, v_max],
                    [u_min, v_max],
                ],
                1.0,
            )
        } else {
            ([[0.0, 0.0]; 4], 0.0)
        };

        for (pos, uv) in positions.into_iter().zip(uvs) {
            self.vertices.push(UiVertex {
                position: pos,
                color,
                uv,
                mode,
            });
        }

        self.indices.extend_from_slice(&[
            base_index,
            base_index + 1,
            base_index + 2,
            base_index,
            base_index + 2,
            base_index + 3,
        ]);
    }
}
