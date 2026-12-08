use gtk::cairo::Context;
use gtk::gdk::RGBA;
use gtk::pango;
use gtk::prelude::*;
use perplexical::core::score::Mark;
use std::f64::consts::{FRAC_PI_2, PI};

fn hex(s: &str) -> RGBA {
    RGBA::parse(s).unwrap()
}

pub fn is_dark() -> bool {
    adw::StyleManager::default().is_dark()
}

pub fn correct_color(dark: bool) -> RGBA {
    if dark { hex("#1f8a56") } else { hex("#26a269") }
}

pub fn present_color(dark: bool) -> RGBA {
    if dark { hex("#f6d32d") } else { hex("#e5a50a") }
}

pub fn window_bg(dark: bool) -> RGBA {
    if dark { hex("#242424") } else { hex("#fafafa") }
}

pub fn set(cr: &Context, c: &RGBA, alpha: f64) {
    cr.set_source_rgba(
        c.red().into(),
        c.green().into(),
        c.blue().into(),
        f64::from(c.alpha()) * alpha,
    );
}

pub fn rounded(cr: &Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    cr.new_path();
    cr.arc(x + w - r, y + r, r, -FRAC_PI_2, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, FRAC_PI_2);
    cr.arc(x + r, y + h - r, r, FRAC_PI_2, PI);
    cr.arc(x + r, y + r, r, PI, 1.5 * PI);
    cr.close_path();
}

/// The rounded square of a tile filling a `size` square at (`x`, `y`).
pub fn tile_path(cr: &Context, (x, y): (f64, f64), size: f64) {
    let inset = size * 0.04;
    rounded(
        cr,
        x + inset,
        y + inset,
        size - 2.0 * inset,
        size - 2.0 * inset,
        size * 0.18,
    );
}

pub struct Tile {
    pub letter: char,
    pub mark: Option<Mark>,
    pub anchor: bool,
    /// Scales the letter, for the solved pulse and a picked-up tile.
    pub scale: f64,
    /// Fades the letter, for the space a dragged letter left.
    pub alpha: f64,
}

impl Tile {
    pub fn new(letter: char, mark: Option<Mark>, anchor: bool) -> Self {
        Self {
            letter,
            mark,
            anchor,
            scale: 1.0,
            alpha: 1.0,
        }
    }
}

/// Draws a lettered tile. Each mark has its own shape as well as its own colour: a letter
/// in its right place sits on a solid tile, one that belongs elsewhere in its word is
/// ringed, and any other sits on a plain tile. Fixed letters carry a small dot.
pub fn draw_tile(w: &impl IsA<gtk::Widget>, cr: &Context, at: (f64, f64), size: f64, t: &Tile) {
    let dark = is_dark();
    let fg = w.as_ref().color();
    let (x, y) = at;
    tile_path(cr, at, size);
    let mut ink = fg;
    match t.mark {
        Some(Mark::Correct) => {
            set(cr, &correct_color(dark), 1.0);
            let _ = cr.fill();
            ink = RGBA::WHITE;
        }
        Some(Mark::Present) => {
            set(cr, &fg, if dark { 0.06 } else { 0.045 });
            let _ = cr.fill();
            let c = present_color(dark);
            let lw = size * 0.065;
            let inset = size * 0.04 + lw / 2.0;
            rounded(
                cr,
                x + inset,
                y + inset,
                size - 2.0 * inset,
                size - 2.0 * inset,
                size * 0.18 - lw / 2.0,
            );
            set(cr, &c, if dark { 0.12 } else { 0.2 });
            let _ = cr.fill_preserve();
            cr.set_line_width(lw);
            set(cr, &c, 1.0);
            let _ = cr.stroke();
        }
        _ => {
            set(cr, &fg, if dark { 0.06 } else { 0.045 });
            let _ = cr.fill();
        }
    }
    if t.anchor && t.letter.is_alphabetic() {
        cr.new_path();
        cr.arc(x + size * 0.8, y + size * 0.2, size * 0.045, 0.0, 2.0 * PI);
        set(cr, &ink, 0.75);
        let _ = cr.fill();
    }
    if t.letter.is_alphabetic() {
        draw_letter(
            w,
            cr,
            (x + size / 2.0, y + size / 2.0),
            size * 0.5 * t.scale,
            t.letter,
            (&ink, t.alpha),
        );
    }
}

pub fn draw_letter(
    w: &impl IsA<gtk::Widget>,
    cr: &Context,
    (cx, cy): (f64, f64),
    px: f64,
    letter: char,
    (color, alpha): (&RGBA, f64),
) {
    let text: String = letter.to_uppercase().collect();
    let layout = w.as_ref().create_pango_layout(Some(&text));
    let mut font = layout
        .context()
        .font_description()
        .unwrap_or_else(pango::FontDescription::new);
    font.set_weight(pango::Weight::Bold);
    font.set_absolute_size(px * f64::from(pango::SCALE));
    layout.set_font_description(Some(&font));
    let (ink_rect, _) = layout.pixel_extents();
    cr.move_to(
        cx - f64::from(ink_rect.x()) - f64::from(ink_rect.width()) / 2.0,
        cy - f64::from(ink_rect.y()) - f64::from(ink_rect.height()) / 2.0,
    );
    set(cr, color, alpha);
    pangocairo::functions::show_layout(cr, &layout);
}
