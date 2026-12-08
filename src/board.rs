use crate::paint::{self, Tile};
use gtk::prelude::*;
use gtk::{gdk, glib};
use perplexical::core::grid::{HOLE, Size};
use perplexical::core::score::Mark;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// How far a press must travel before it becomes a drag rather than a tap.
const DRAG_THRESHOLD: f64 = 8.0;

#[derive(Clone, Copy)]
pub struct HintMark {
    pub target: usize,
    pub source: usize,
}

#[derive(Clone, Copy)]
pub enum Action {
    /// A tap, click, Space or Enter on a space.
    Tap(usize),
    /// A letter dragged from one space and dropped on another.
    Swap(usize, usize),
    /// Escape: put down the picked-up letter.
    Cancel,
}

#[derive(Clone, Copy)]
struct Drag {
    from: usize,
    x: f64,
    y: f64,
    over: Option<usize>,
}

#[derive(Default)]
struct State {
    size: Size,
    letters: Vec<char>,
    marks: Vec<Option<Mark>>,
    selected: Option<usize>,
    hint: Option<HintMark>,
    drag: Option<Drag>,
    pulse: f64,
}

type Handler = Rc<RefCell<Option<Box<dyn Fn(Action)>>>>;
type Tiles = Rc<RefCell<Vec<Option<gtk::DrawingArea>>>>;

fn redraw_all(tiles: &Tiles, top: &gtk::DrawingArea) {
    for d in tiles.borrow().iter().flatten() {
        d.queue_draw();
    }
    top.queue_draw();
}

pub struct BoardView {
    pub widget: gtk::AspectFrame,
    grid: gtk::Grid,
    tiles: Tiles,
    top: gtk::DrawingArea,
    state: Rc<RefCell<State>>,
    handler: Handler,
}

impl BoardView {
    pub fn new() -> Rc<Self> {
        let state: Rc<RefCell<State>> = Rc::new(RefCell::new(State {
            pulse: 1.0,
            ..Default::default()
        }));
        let handler: Handler = Rc::default();
        let grid = gtk::Grid::builder()
            .row_homogeneous(true)
            .column_homogeneous(true)
            .build();
        let top = gtk::DrawingArea::builder().can_target(false).build();
        let st = state.clone();
        top.set_draw_func(move |w, cr, width, _| draw_top(w, cr, width, &st.borrow()));
        let tiles: Tiles = Rc::default();
        let overlay = gtk::Overlay::builder().child(&grid).build();
        overlay.add_overlay(&top);
        attach_pointer(&overlay, &state, &handler, &tiles, &top);
        let frame = gtk::AspectFrame::builder()
            .ratio(1.0)
            .obey_child(false)
            .child(&overlay)
            .build();
        frame.add_css_class("board");
        frame.set_accessible_role(gtk::AccessibleRole::Grid);
        frame.update_property(&[gtk::accessible::Property::Label("Board")]);
        let view = Rc::new(Self {
            widget: frame,
            grid,
            tiles,
            top,
            state,
            handler,
        });
        let weak = Rc::downgrade(&view);
        adw::StyleManager::default().connect_dark_notify(move |_| {
            if let Some(v) = weak.upgrade() {
                v.redraw();
            }
        });
        view
    }

    pub fn connect_action(&self, f: impl Fn(Action) + 'static) {
        *self.handler.borrow_mut() = Some(Box::new(f));
    }

    /// Lays out the spaces for a grid of this size, and clears every mark.
    pub fn set_size(&self, size: Size) {
        {
            let mut s = self.state.borrow_mut();
            s.size = size;
            s.letters = vec![HOLE; size.cells()];
            s.marks = vec![None; size.cells()];
            s.selected = None;
            s.hint = None;
            s.drag = None;
            s.pulse = 1.0;
        }
        let mut tiles = self.tiles.borrow_mut();
        if tiles.len() == size.cells() {
            return;
        }
        while let Some(c) = self.grid.first_child() {
            self.grid.remove(&c);
        }
        tiles.clear();
        for i in 0..size.cells() {
            if size.is_hole(i) {
                tiles.push(None);
                continue;
            }
            let tile = gtk::DrawingArea::builder()
                .accessible_role(gtk::AccessibleRole::Button)
                .focusable(true)
                .hexpand(true)
                .vexpand(true)
                .build();
            let st = self.state.clone();
            tile.set_draw_func(move |w, cr, width, height| {
                draw_space(w, cr, width, height, i, &st.borrow())
            });
            attach_keys(&tile, i, &self.handler, &self.state);
            let (r, c) = size.row_col(i);
            self.grid.attach(&tile, c as i32, r as i32, 1, 1);
            tiles.push(Some(tile));
        }
    }

    pub fn set_board(&self, letters: &[char], marks: &[Option<Mark>]) {
        {
            let mut s = self.state.borrow_mut();
            s.letters = letters.to_vec();
            s.marks = marks.to_vec();
        }
        self.update_labels();
        self.redraw();
    }

    pub fn selected(&self) -> Option<usize> {
        self.state.borrow().selected
    }

    pub fn select(&self, i: Option<usize>) {
        self.state.borrow_mut().selected = i;
        self.update_labels();
        self.redraw();
    }

    pub fn set_hint(&self, hint: Option<HintMark>) {
        self.state.borrow_mut().hint = hint;
        self.redraw();
        if let Some(h) = hint {
            self.focus_cell(h.target);
        }
    }

    pub fn focus_cell(&self, i: usize) {
        if let Some(Some(t)) = self.tiles.borrow().get(i) {
            t.grab_focus();
        }
    }

    pub fn pulse(&self, done: impl FnOnce() + 'static) {
        let start = Rc::new(Cell::new(None::<i64>));
        let state = self.state.clone();
        let tiles: Vec<gtk::DrawingArea> = self.tiles.borrow().iter().flatten().cloned().collect();
        let done = RefCell::new(Some(done));
        self.top.add_tick_callback(move |_, clock| {
            let now = clock.frame_time();
            let t0 = start.get().unwrap_or_else(|| {
                start.set(Some(now));
                now
            });
            let t = (now - t0) as f64 / 600_000.0;
            let stop = t >= 1.0;
            state.borrow_mut().pulse = if stop {
                1.0
            } else {
                1.0 + 0.18 * (t * std::f64::consts::PI).sin()
            };
            for d in &tiles {
                d.queue_draw();
            }
            if stop {
                if let Some(f) = done.borrow_mut().take() {
                    f();
                }
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    }

    pub fn redraw(&self) {
        redraw_all(&self.tiles, &self.top);
    }

    fn update_labels(&self) {
        let s = self.state.borrow();
        for (i, tile) in self.tiles.borrow().iter().enumerate() {
            let Some(tile) = tile else { continue };
            let (r, c) = s.size.row_col(i);
            let letter = s
                .letters
                .get(i)
                .filter(|l| l.is_alphabetic())
                .map(|l| l.to_uppercase().collect::<String>());
            let mut label = format!("Row {}, column {}", r + 1, c + 1);
            if let Some(l) = letter {
                label.push_str(&format!(", {l}"));
                if let Some(Some(m)) = s.marks.get(i) {
                    label.push_str(", ");
                    label.push_str(m.describe());
                }
                if s.size.is_anchor(i) {
                    label.push_str(", fixed");
                }
                if s.selected == Some(i) {
                    label.push_str(", picked up");
                }
            }
            tile.update_property(&[gtk::accessible::Property::Label(&label)]);
        }
    }
}

fn cell_at(s: &State, width: f64, x: f64, y: f64) -> Option<usize> {
    let n = s.size.n();
    if n == 0 || width <= 0.0 || x < 0.0 || y < 0.0 {
        return None;
    }
    let cell = width / n as f64;
    let (c, r) = ((x / cell) as usize, (y / cell) as usize);
    (r < n && c < n).then(|| s.size.index(r, c))
}

fn attach_pointer(
    overlay: &gtk::Overlay,
    state: &Rc<RefCell<State>>,
    handler: &Handler,
    tiles: &Tiles,
    top: &gtk::DrawingArea,
) {
    let fire = {
        let handler = handler.clone();
        move |a: Action| {
            if let Some(f) = handler.borrow().as_ref() {
                f(a);
            }
        }
    };
    let drag = gtk::GestureDrag::new();
    let pressed: Rc<Cell<Option<(usize, f64, f64)>>> = Rc::default();
    {
        let state = state.clone();
        let pressed = pressed.clone();
        drag.connect_drag_begin(move |g, x, y| {
            let w = f64::from(g.widget().map_or(0, |w| w.width()));
            let s = state.borrow();
            match cell_at(&s, w, x, y).filter(|&i| s.size.is_letter(i)) {
                Some(i) => {
                    g.set_state(gtk::EventSequenceState::Claimed);
                    pressed.set(Some((i, x, y)));
                }
                None => pressed.set(None),
            }
        });
    }
    {
        let state = state.clone();
        let pressed = pressed.clone();
        let tiles = tiles.clone();
        let top = top.clone();
        drag.connect_drag_update(move |g, dx, dy| {
            let Some((from, x0, y0)) = pressed.get() else {
                return;
            };
            let mut s = state.borrow_mut();
            if s.drag.is_none() {
                if dx.hypot(dy) < DRAG_THRESHOLD || !s.size.is_movable(from) {
                    return;
                }
                s.selected = None;
            }
            let (x, y) = (x0 + dx, y0 + dy);
            let w = f64::from(g.widget().map_or(0, |w| w.width()));
            let over = cell_at(&s, w, x, y).filter(|&i| i != from && s.size.is_movable(i));
            s.drag = Some(Drag { from, x, y, over });
            drop(s);
            redraw_all(&tiles, &top);
        });
    }
    {
        let state = state.clone();
        let tiles = tiles.clone();
        let top = top.clone();
        drag.connect_drag_end(move |_, _, _| {
            let Some((from, _, _)) = pressed.take() else {
                return;
            };
            let dropped = state.borrow_mut().drag.take();
            redraw_all(&tiles, &top);
            match dropped {
                Some(d) => {
                    if let Some(to) = d.over {
                        fire(Action::Swap(d.from, to));
                    }
                }
                None => fire(Action::Tap(from)),
            }
        });
    }
    overlay.add_controller(drag);
}

fn attach_keys(tile: &gtk::DrawingArea, i: usize, handler: &Handler, state: &Rc<RefCell<State>>) {
    let fire = {
        let handler = handler.clone();
        move |a: Action| {
            if let Some(f) = handler.borrow().as_ref() {
                f(a);
            }
        }
    };
    let keys = gtk::EventControllerKey::new();
    let state = state.clone();
    keys.connect_key_pressed(move |_, key, _, _| match key {
        gdk::Key::space | gdk::Key::Return | gdk::Key::KP_Enter => {
            fire(Action::Tap(i));
            glib::Propagation::Stop
        }
        gdk::Key::Escape if state.borrow().selected.is_some() => {
            fire(Action::Cancel);
            glib::Propagation::Stop
        }
        _ => glib::Propagation::Proceed,
    });
    tile.add_controller(keys);
    let focus = gtk::EventControllerFocus::new();
    focus.connect_enter(|c| {
        if let Some(w) = c.widget() {
            w.queue_draw();
        }
    });
    focus.connect_leave(|c| {
        if let Some(w) = c.widget() {
            w.queue_draw();
        }
    });
    tile.add_controller(focus);
}

fn outline(cr: &gtk::cairo::Context, size: f64, color: &gtk::gdk::RGBA, width: f64, dashed: bool) {
    paint::tile_path(cr, (0.0, 0.0), size);
    cr.set_line_width(width);
    if dashed {
        cr.set_dash(&[size * 0.08, size * 0.06], 0.0);
    }
    paint::set(cr, color, 0.9);
    let _ = cr.stroke();
    cr.set_dash(&[], 0.0);
}

fn draw_space(
    w: &gtk::DrawingArea,
    cr: &gtk::cairo::Context,
    width: i32,
    height: i32,
    i: usize,
    s: &State,
) {
    let fg = w.color();
    let size = f64::from(width.min(height));
    cr.translate(
        (f64::from(width) - size) / 2.0,
        (f64::from(height) - size) / 2.0,
    );
    let Some(&letter) = s.letters.get(i) else {
        return;
    };
    let anchor = s.size.is_anchor(i);
    let lifted = s.drag.is_some_and(|d| d.from == i);
    let mut tile = Tile::new(letter, s.marks.get(i).copied().flatten(), anchor);
    tile.scale = if anchor { 1.0 } else { s.pulse };
    if lifted {
        tile.alpha = 0.25;
    }
    if s.selected == Some(i) {
        tile.scale = 1.12;
    }
    paint::draw_tile(w, cr, (0.0, 0.0), size, &tile);
    if let Some(h) = s.hint.filter(|h| h.target == i || h.source == i) {
        outline(cr, size, &fg, size * 0.04, true);
        if h.source == i {
            paint::tile_path(cr, (0.0, 0.0), size);
            paint::set(cr, &fg, 0.08);
            let _ = cr.fill();
        }
    }
    if s.selected == Some(i) || s.drag.is_some_and(|d| d.over == Some(i)) {
        outline(cr, size, &fg, size * 0.07, false);
    }
    if w.has_visible_focus() {
        paint::tile_path(cr, (0.0, 0.0), size);
        cr.set_line_width(2.0);
        paint::set(cr, &fg, 0.6);
        let _ = cr.stroke();
    }
}

/// Draws the letter being dragged, under the finger or pointer.
fn draw_top(w: &gtk::DrawingArea, cr: &gtk::cairo::Context, width: i32, s: &State) {
    let Some(d) = s.drag else { return };
    let n = s.size.n();
    if n == 0 {
        return;
    }
    let cell = f64::from(width) / n as f64;
    let size = cell * 1.12;
    let fg = w.color();
    let at = (d.x - size / 2.0, d.y - size / 2.0);
    paint::tile_path(cr, (at.0 + size * 0.03, at.1 + size * 0.06), size);
    paint::set(cr, &gtk::gdk::RGBA::BLACK, 0.18);
    let _ = cr.fill();
    paint::tile_path(cr, at, size);
    paint::set(cr, &paint::window_bg(paint::is_dark()), 1.0);
    let _ = cr.fill();
    let letter = s.letters.get(d.from).copied().unwrap_or(HOLE);
    let tile = Tile::new(letter, s.marks.get(d.from).copied().flatten(), false);
    paint::draw_tile(w, cr, at, size, &tile);
    paint::tile_path(cr, at, size);
    cr.set_line_width(size * 0.04);
    paint::set(cr, &fg, 0.5);
    let _ = cr.stroke();
}
