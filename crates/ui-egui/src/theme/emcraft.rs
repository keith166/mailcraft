// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! EM Craft: a personal light look (not part of upstream MailCraft). One bright white page from
//! the title bar to the panes, parted by soft hairlines rather than a grey frame; the ribbon part
//! of the page; roomy rows with a plain wash for the selected one; no lines between the panes; softly rounded controls; a light grey under the pointer. Only the
//! greys, the corners and how those parts are drawn are its own: the accent, high contrast and the
//! fixed colours (a flag, the categories, the calendars) are the light theme's. The values are an
//! original palette, checked by `theme_contrast_tests.rs` like the others.

use egui::{Color32, Stroke};

use super::Tokens;
use super::accent::{Accent, DEFAULT_CUSTOM_COLOR, custom_ink};

/// The WCAG contrast ratio of two colours.
fn ratio(a: Color32, b: Color32) -> f32 {
    let lin = |v: u8| {
        let c = f32::from(v) / 255.0;
        if c <= 0.039_28 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let lum = |c: Color32| 0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b());
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

impl Tokens {
    /// The EM Craft palette in the blue accent. Everything that is not a grey, a corner or how the
    /// bands and rows are drawn is the light palette's ([`Tokens::light`]).
    pub fn em_craft() -> Tokens {
        let t = Tokens::light();
        // White panes and ribbon on a frame of the faintest grey.
        let white = Color32::WHITE;
        let window = hex(0xF8F9FA);
        let text = hex(0x1C1E21);
        let dim = hex(0x5A5D63);
        let hover = hex(0xEEF0F3);
        let border = hex(0xEFF0F2);
        let input_border = hex(0x7C8088);
        Tokens {
            title_bar: window,
            tab_strip: window,
            nav: window,
            canvas: window,
            status_bar: window,
            lane: hex(0xF2F3F5),
            ribbon: white,
            menu: white,
            panel: white,
            surface: white,
            input: white,
            border,
            border_strong: hex(0xE1E3E7),
            border_faint: hex(0xEDEEF0),
            rule: hex(0xE6E8EB),
            text,
            text_dim: dim,
            group_label: dim,
            text_disabled: hex(0x7F8288),
            icon: hex(0x3B3E44),
            hover,
            pressed: hex(0xDDE0E4),
            input_border,
            field_edge: input_border,
            selection_unfocused: hex(0xEDEEF0),
            selection_edge_unfocused: hex(0x82868D),
            off_hours: hex(0xF5F6F7),
            pill_quiet: hex(0xE9EBEE),
            track: hex(0xD6D9DD),
            // The ribbon is part of the page: a hairline under it, no card; no line between the panes.
            ribbon_edge: Stroke::new(1.0, border),
            pane_rule: false,
            hover_subtle: hover.linear_multiply(0.7),
            hover_nav: white.lerp_to_gamma(hover, 0.8),
            surface_sunken: hex(0xF6F7F8),
            backstage_column: hex(0xF6F7F8),
            backstage_ink: text,
            ink_on_light: text,
            // Roomy rows, rounded controls, nothing in capitals, no filled bands.
            dense: false,
            sheet_radius: 0,
            control_radius: 5,
            status_band: false,
            tab_caps: false,
            file_tab_fill: false,
            row_bar: false,
            roomy: true,
            ..t
        }
    }

    /// The tokens of EM Craft in `accent` (with `custom` as the colour when the accent is a custom
    /// one, fitted to EM Craft's white sheets), with high contrast on or off. High contrast gives
    /// it the light theme's stronger greys; the corners stay EM Craft's.
    pub fn build_em_craft(accent: Accent, custom: Option<Color32>, high_contrast: bool) -> Tokens {
        let base = Tokens::em_craft();
        let base = if high_contrast { base.high_contrast() } else { base };
        let t = match accent {
            Accent::Custom => base.with_accent(custom_ink(custom.unwrap_or(DEFAULT_CUSTOM_COLOR), &base)),
            a => base.with_accent(a.ink(false, high_contrast, custom)),
        };
        if high_contrast {
            return t;
        }
        // A selected message is a plain wash of the accent with no outline round it; while the
        // list has no focus, a light grey.
        // The wash is as strong as it can be (a fifth of the accent at most) while the row's text
        // still reads on it; with an accent where none does, the light theme's selection is kept.
        let reads = |wash: Color32| {
            [t.text, t.text_dim, t.accent_text, t.text_ink_on(t.accent_text, wash), t.text_ink_on(t.overdue, wash), t.text_ink_on(t.red, wash)]
                .iter()
                .all(|ink| ratio(*ink, wash) >= 4.6)
        };
        let wash = (0..=10).map(|i| Color32::WHITE.lerp_to_gamma(t.accent, 0.2 - 0.02 * i as f32)).find(|w| reads(*w));
        match wash {
            Some(wash) if wash != Color32::WHITE => {
                Tokens { selection: wash, selection_edge: wash, selection_unfocused: hex(0xE8EAED), selection_edge_unfocused: hex(0xE8EAED), ..t }
            }
            _ => t,
        }
    }
}
