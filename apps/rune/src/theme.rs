//! The spec's colors and type in Rune's terms, and the rune-kit theme the controls draw with.

use rune::color::srgb_decode;
use rune::{Color, El, TextStyle, col};
use rune_kit::{
    BySize, ButtonMetrics, CheckboxColors, FieldMetrics, Kit, MenuMetrics, PaletteSeed,
    PopupRowMetrics, ProgressMetrics, SegmentedMetrics, SwitchLook, SwitchMetrics,
};

use crate::spec;

/// A spec color, `0xrrggbb` in sRGB, as Rune's linear color.
pub fn c(rgb: u32) -> Color {
    let ch = |shift: u32| srgb_decode(((rgb >> shift) & 0xff) as f32 / 255.0);
    Color { r: ch(16), g: ch(8), b: ch(0), a: 1.0 }
}

/// Sans-serif text of `size` at `weight` (400 regular, 600 semibold, 700 bold).
pub const fn font(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight)
}

pub const REGULAR: f32 = 400.0;
pub const SEMIBOLD: f32 = 600.0;
pub const BOLD: f32 = 700.0;

/// A spec shadow as Rune's drop shadow.
pub fn shadow(e: El, s: spec::Shadow) -> El {
    e.shadow(s.y, s.blur, c(s.color).alpha(s.alpha))
}

/// A card: white, rounded, with the card shadow.
pub fn card() -> El {
    shadow(col().fill(c(spec::CARD_BG)).radius(spec::CARD_RADIUS), spec::SHADOW_CARD)
}

/// The rune-kit theme of the app: a light palette from the spec's page, ink and primary colors,
/// with the controls measured as the spec measures them.
pub fn kit() -> Kit {
    let mut k = Kit::from_palette(PaletteSeed {
        bg: c(spec::CARD_BG),
        fg: c(spec::TEXT),
        accent: c(spec::PRIMARY),
    });
    let white = c(spec::PRIMARY_TEXT);
    // Text, the switch track (on: accent, off: layer 4), the segmented track and pill, the
    // primary button (contrast), the outline button's ring and the progress bar.
    k.c.text_base = c(spec::TEXT);
    k.c.text_muted = c(spec::MUTED);
    k.c.std_text = c(spec::TEXT);
    k.c.bg_accent = c(spec::PRIMARY);
    k.c.layer_04 = c(spec::SWITCH_OFF);
    k.c.knob = white;
    k.c.knob_on = white;
    k.c.layer_01 = c(spec::SEGMENT_TRACK);
    k.c.bg_base = c(spec::CARD_BG);
    k.c.bg_contrast = c(spec::PRIMARY);
    k.c.text_contrast = white;
    k.c.border_muted = c(spec::SECONDARY_BORDER);
    k.c.border_weak = c(spec::INPUT_BORDER);
    k.c.surface_base = c(spec::TRACK);
    k.c.border_active = c(spec::PRIMARY);
    k.c.surface_raised = c(spec::CARD_BG);
    k.c.surface_raised_hover = c(spec::MENU_HOVER);

    let switch = SwitchMetrics {
        track_width: spec::SWITCH_WIDTH,
        track_height: spec::SWITCH_HEIGHT,
        knob_width: 18.0,
        knob_height: 18.0,
        inset: 2.0,
    };
    k.metrics.switch = Some(BySize { mini: switch, small: switch, regular: switch, large: switch, extra_large: switch });
    k.metrics.switch_look = Some(SwitchLook { track_border: 0.0, ..SwitchLook::flat(&k) });
    let button = ButtonMetrics { height: spec::CONTROL_HEIGHT, padding_x: 16.0, radius: 8.0, icon: 16.0 };
    k.metrics.button = Some(BySize { mini: button, small: button, regular: button, large: button, extra_large: button });
    k.metrics.field = Some(FieldMetrics {
        height: spec::CONTROL_HEIGHT,
        large_height: spec::CONTROL_HEIGHT,
        padding_x: 12.0,
        radius: 8.0,
        ..FieldMetrics::kit(&k)
    });
    k.metrics.segmented = Some(SegmentedMetrics {
        height: spec::SEGMENT_HEIGHT + 4.0,
        padding_x: 8.0,
        radius: 8.0,
        inset: 2.0,
        gap: 0.0,
    });
    k.metrics.progress = Some(ProgressMetrics { height: spec::PROGRESS_HEIGHT, border_width: 0.0, fill_radius: 3.0 });
    k.metrics.checkbox = Some(CheckboxColors { fill: c(spec::PRIMARY), border: c(spec::PRIMARY), mark: white });
    k.metrics.popup_row = Some(PopupRowMetrics { height: spec::MENU_ITEM_HEIGHT, radius: 6.0 });
    k.metrics.menu = Some(MenuMetrics { padding: spec::MENU_PADDING, ..MenuMetrics::kit(&k) });
    k
}
