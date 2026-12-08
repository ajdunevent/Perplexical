use crate::board::{Action, BoardView, HintMark};
use crate::dialogs;
use crate::storage::{self, Progress, Record, Settings};
use adw::prelude::*;
use gtk::{gio, glib};
use perplexical::core::game::{Game, Swap};
use perplexical::core::generator::Seed;
use perplexical::core::grid::Size;
use perplexical::core::lang::Language;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

#[derive(Default)]
struct Timer {
    total: Duration,
    since: Option<Instant>,
    stopped: bool,
}

impl Timer {
    fn elapsed(&self) -> Duration {
        self.total + self.since.map_or(Duration::ZERO, |s| s.elapsed())
    }

    fn run(&mut self, on: bool) {
        if self.stopped {
            return;
        }
        match (on, self.since) {
            (true, None) => self.since = Some(Instant::now()),
            (false, Some(s)) => {
                self.total += s.elapsed();
                self.since = None;
            }
            _ => {}
        }
    }

    fn reset(&mut self, total: Duration) {
        *self = Timer {
            total,
            ..Default::default()
        };
    }

    fn stop(&mut self) {
        self.run(false);
        self.stopped = true;
    }
}

pub struct Window {
    pub window: adw::ApplicationWindow,
    title: adw::WindowTitle,
    hint_label: gtk::Label,
    hint_button: gtk::Button,
    hint_badge: gtk::Label,
    lower: gtk::Stack,
    chooser_heading: gtk::Label,
    chooser_body: gtk::Label,
    chooser_buttons: Vec<(Size, gtk::Button)>,
    board: Rc<BoardView>,
    game: RefCell<Game>,
    settings: RefCell<Settings>,
    progress: RefCell<Progress>,
    timer: RefCell<Timer>,
    solved: Cell<bool>,
    awaiting: Cell<bool>,
}

fn icon_button(icon: &str, tooltip: &str, action: &str) -> gtk::Button {
    let b = gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(tooltip)
        .action_name(action)
        .build();
    b.add_css_class("flat");
    b.add_css_class("bar-button");
    b.update_property(&[gtk::accessible::Property::Label(tooltip)]);
    b
}

fn main_menu() -> gio::Menu {
    let menu = gio::Menu::new();
    let game = gio::Menu::new();
    game.append(Some("_New Puzzle"), Some("win.new-puzzle"));
    game.append(Some("_Play Seed…"), Some("win.play-seed"));
    game.append(Some("Puzzle _Info"), Some("win.puzzle-info"));
    let languages = gio::Menu::new();
    for l in Language::ALL {
        let item = gio::MenuItem::new(Some(l.name()), None);
        item.set_action_and_target_value(Some("win.language"), Some(&l.code().to_variant()));
        languages.append_item(&item);
    }
    game.append_submenu(Some("_Language"), &languages);
    menu.append_section(None, &game);
    let help = gio::Menu::new();
    help.append(Some("_How to Play"), Some("win.help"));
    help.append(Some("_Keyboard Shortcuts"), Some("win.shortcuts"));
    help.append(Some("_About Perplexical"), Some("win.about"));
    menu.append_section(None, &help);
    menu
}

fn random_u64() -> u64 {
    (u64::from(glib::random_int()) << 32) | u64::from(glib::random_int())
}

fn swaps_text(n: usize) -> String {
    if n == 1 {
        "1 swap".to_string()
    } else {
        format!("{n} swaps")
    }
}

impl Window {
    pub fn new(app: &adw::Application) -> Rc<Self> {
        let settings = Settings::load();
        let progress = Progress::load();
        let saved = storage::load_current();
        let restored = saved
            .as_ref()
            .and_then(|s| Game::restore(s).map(|g| (g, s.elapsed_ms)));
        let awaiting = restored.is_none();
        let (game, elapsed) = match restored {
            Some((g, ms)) => (g, Duration::from_millis(ms)),
            None => (
                Self::fresh_game(settings.size, settings.language, &progress),
                Duration::ZERO,
            ),
        };

        let window = adw::ApplicationWindow::builder()
            .application(app)
            .title("Perplexical")
            .default_width(settings.window_width)
            .default_height(settings.window_height)
            .width_request(360)
            .height_request(294)
            .maximized(settings.maximized)
            .build();

        let title = adw::WindowTitle::new("Perplexical", "");
        let header = adw::HeaderBar::builder().title_widget(&title).build();
        let menu = gtk::MenuButton::builder()
            .icon_name("open-menu-symbolic")
            .menu_model(&main_menu())
            .primary(true)
            .tooltip_text("Main Menu")
            .build();
        header.pack_end(&menu);

        let board = BoardView::new();
        let hint_label = gtk::Label::builder()
            .wrap(true)
            .justify(gtk::Justification::Center)
            .valign(gtk::Align::Start)
            .hexpand(true)
            .build();
        let hint_area = gtk::Box::builder()
            .height_request(52)
            .margin_bottom(6)
            .margin_start(18)
            .margin_end(18)
            .accessible_role(gtk::AccessibleRole::Status)
            .build();
        hint_area.append(&hint_label);
        let chooser_heading = gtk::Label::builder()
            .css_classes(["title-3", "stage-heading"])
            .valign(gtk::Align::End)
            .build();
        let chooser_body = gtk::Label::builder()
            .wrap(true)
            .justify(gtk::Justification::Center)
            .css_classes(["dim-label"])
            .build();
        let buttons_box = gtk::Box::builder()
            .spacing(12)
            .halign(gtk::Align::Center)
            .homogeneous(true)
            .build();
        let chooser_buttons: Vec<(Size, gtk::Button)> = Size::ALL
            .into_iter()
            .map(|s| {
                let b = gtk::Button::builder()
                    .label(s.name())
                    .css_classes(["pill"])
                    .build();
                buttons_box.append(&b);
                (s, b)
            })
            .collect();
        let chooser = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(8)
            .margin_start(18)
            .margin_end(18)
            .margin_bottom(12)
            .valign(gtk::Align::Start)
            .build();
        chooser.append(&chooser_body);
        chooser.append(&buttons_box);
        let lower = gtk::Stack::builder()
            .vhomogeneous(true)
            .margin_top(20)
            .transition_type(gtk::StackTransitionType::Crossfade)
            .build();
        lower.add_named(&hint_area, Some("hint"));
        lower.add_named(&chooser, Some("choose"));
        let content = crate::stage::Stage::new(&chooser_heading, &board.widget, &lower);

        let bar = gtk::CenterBox::new();
        let left = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        left.append(&icon_button("edit-undo-symbolic", "Undo", "win.undo"));
        left.append(&icon_button("edit-redo-symbolic", "Redo", "win.redo"));
        let right = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let hint_button = icon_button("perplexical-hint-symbolic", "Hint", "win.hint");
        let hint_badge = gtk::Label::builder()
            .halign(gtk::Align::End)
            .valign(gtk::Align::End)
            .can_target(false)
            .visible(false)
            .css_classes(["count-badge"])
            .build();
        hint_badge.set_accessible_role(gtk::AccessibleRole::Presentation);
        let hint_overlay = gtk::Overlay::builder().child(&hint_button).build();
        hint_overlay.add_overlay(&hint_badge);
        right.append(&hint_overlay);
        right.append(&icon_button(
            "view-refresh-symbolic",
            "Restart",
            "win.restart",
        ));
        bar.set_start_widget(Some(&left));
        bar.set_end_widget(Some(&right));
        bar.set_margin_start(6);
        bar.set_margin_end(6);
        bar.set_margin_top(6);
        bar.set_margin_bottom(6);

        let view = adw::ToolbarView::new();
        view.add_top_bar(&header);
        view.set_content(Some(&content));
        view.add_bottom_bar(&bar);
        window.set_content(Some(&view));

        let w = Rc::new(Self {
            window,
            title,
            hint_label,
            hint_button,
            hint_badge,
            lower,
            chooser_heading,
            chooser_body,
            chooser_buttons,
            board,
            game: RefCell::new(game),
            settings: RefCell::new(settings),
            progress: RefCell::new(progress),
            timer: RefCell::new(Timer::default()),
            solved: Cell::new(false),
            awaiting: Cell::new(awaiting),
        });
        w.timer.borrow_mut().reset(elapsed);
        for (s, b) in &w.chooser_buttons {
            let weak = Rc::downgrade(&w);
            let s = *s;
            b.connect_clicked(move |_| {
                if let Some(w) = weak.upgrade() {
                    w.lower.set_visible_child_name("hint");
                    w.chooser_heading.set_label("");
                    w.new_puzzle(s);
                }
            });
        }
        w.install_actions();
        w.connect_signals();
        w.load_game();
        w
    }

    pub fn present(self: &Rc<Self>) {
        self.window.present();
        self.update_timer();
        if self.awaiting.get() {
            self.show_chooser("New Puzzle", "Choose a size.");
        }
    }

    fn show_chooser(&self, heading: &str, body: &str) {
        let current = self.settings.borrow().size;
        self.chooser_heading.set_label(heading);
        self.chooser_body.set_label(body);
        for (s, b) in &self.chooser_buttons {
            if *s == current {
                b.add_css_class("suggested-action");
            } else {
                b.remove_css_class("suggested-action");
            }
        }
        self.lower.set_visible_child_name("choose");
        if let Some((_, b)) = self.chooser_buttons.iter().find(|(s, _)| *s == current) {
            b.grab_focus();
        }
    }

    /// A new puzzle, skipping any whose words were all solved before.
    fn fresh_game(size: Size, language: Language, progress: &Progress) -> Game {
        let mut game = Game::new(Seed::new(language, size, random_u64()));
        for _ in 0..50 {
            if !progress.completed.contains_key(&game.key) {
                break;
            }
            game = Game::new(Seed::new(language, size, random_u64()));
        }
        game
    }

    fn connect_signals(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        self.board.connect_action(move |a| {
            if let Some(w) = weak.upgrade() {
                w.on_action(a);
            }
        });
        let weak = Rc::downgrade(self);
        self.window.connect_close_request(move |_| {
            if let Some(w) = weak.upgrade() {
                w.save();
            }
            glib::Propagation::Proceed
        });
        for prop in ["suspended", "visible"] {
            let weak = Rc::downgrade(self);
            self.window.connect_notify_local(Some(prop), move |_, _| {
                if let Some(w) = weak.upgrade() {
                    w.update_timer();
                }
            });
        }
    }

    fn update_timer(&self) {
        let running = self.window.is_visible() && !self.window.is_suspended() && !self.solved.get();
        self.timer.borrow_mut().run(running);
    }

    fn install_actions(self: &Rc<Self>) {
        let add = |name: &str, f: fn(&Rc<Self>)| {
            let action = gio::SimpleAction::new(name, None);
            let weak = Rc::downgrade(self);
            action.connect_activate(move |_, _| {
                if let Some(w) = weak.upgrade() {
                    f(&w);
                }
            });
            self.window.add_action(&action);
        };
        add("undo", |w| w.step(|g| g.undo()));
        add("redo", |w| w.step(|g| g.redo()));
        add("restart", |w| {
            if w.game.borrow_mut().restart() {
                w.after_change(None);
            }
        });
        add("hint", Self::hint);
        add("new-puzzle", |w| w.choose_new("Choose a size."));
        add("play-seed", |w| {
            let weak = Rc::downgrade(w);
            dialogs::play_seed(&w.window, move |seed| {
                if let Some(w) = weak.upgrade() {
                    w.lower.set_visible_child_name("hint");
                    w.chooser_heading.set_label("");
                    w.start(Game::new(seed), Duration::ZERO);
                }
            });
        });
        add("puzzle-info", |w| {
            dialogs::puzzle_info(&w.window, w.game.borrow().seed)
        });
        add("help", |w| dialogs::how_to_play(&w.window));
        let current = self.settings.borrow().language.code().to_variant();
        let language =
            gio::SimpleAction::new_stateful("language", Some(glib::VariantTy::STRING), &current);
        let weak = Rc::downgrade(self);
        language.connect_change_state(move |a, value| {
            let Some(w) = weak.upgrade() else { return };
            let Some(l) = value.and_then(|v| v.str()).and_then(Language::from_code) else {
                return;
            };
            a.set_state(&l.code().to_variant());
            if w.settings.borrow().language == l {
                return;
            }
            w.settings.borrow_mut().language = l;
            w.settings.borrow().save();
            w.choose_new(&format!("Words in {}. Choose a size.", l.name()));
        });
        self.window.add_action(&language);
        add("shortcuts", |w| dialogs::shortcuts(&w.window));
        add("about", |w| dialogs::about(&w.window));
    }

    /// Leaves the current puzzle and asks for the size of the next.
    fn choose_new(&self, body: &str) {
        self.awaiting.set(true);
        self.timer.borrow_mut().reset(Duration::ZERO);
        storage::save_current(None);
        self.load_game();
        self.show_chooser("New Puzzle", body);
    }

    fn new_puzzle(&self, size: Size) {
        self.settings.borrow_mut().size = size;
        let language = self.settings.borrow().language;
        let game = Self::fresh_game(size, language, &self.progress.borrow());
        self.start(game, Duration::ZERO);
    }

    fn start(&self, game: Game, elapsed: Duration) {
        self.awaiting.set(false);
        *self.game.borrow_mut() = game;
        self.timer.borrow_mut().reset(elapsed);
        self.load_game();
        self.update_timer();
        self.save();
    }

    fn load_game(&self) {
        self.hint_label.set_label("");
        let g = self.game.borrow();
        self.board.set_size(g.size);
        if self.awaiting.get() {
            self.solved.set(true);
            self.title.set_subtitle("");
        } else {
            self.solved.set(false);
            self.board.set_board(&g.board, &g.marks());
        }
        drop(g);
        self.update_subtitle();
        self.refresh_actions();
        self.update_badge();
    }

    fn update_subtitle(&self) {
        if self.awaiting.get() {
            self.title.set_subtitle("");
            return;
        }
        let g = self.game.borrow();
        self.title.set_subtitle(&format!(
            "{} · {} · {}",
            g.seed.language.name(),
            g.size.name(),
            swaps_text(g.swaps())
        ));
    }

    fn refresh_actions(&self) {
        let g = self.game.borrow();
        let playing = !self.solved.get();
        let set = |name: &str, on: bool| {
            if let Some(a) = self.window.lookup_action(name) {
                a.downcast::<gio::SimpleAction>().unwrap().set_enabled(on);
            }
        };
        set("undo", playing && g.can_undo());
        set("redo", playing && g.can_redo());
        set("restart", playing && g.can_undo());
        set("hint", playing);
        if !playing {
            self.hint_badge.add_css_class("dimmed");
        } else {
            self.hint_badge.remove_css_class("dimmed");
        }
    }

    /// Tapping picks up a letter; tapping a second swaps the two. Tapping the picked-up
    /// letter again, or a fixed letter, puts it down.
    fn on_action(self: &Rc<Self>, action: Action) {
        if self.solved.get() {
            return;
        }
        let movable = |i: usize| self.game.borrow().is_movable(i);
        match action {
            Action::Tap(i) => match self.board.selected() {
                None if movable(i) => self.board.select(Some(i)),
                None => {}
                Some(s) if s != i && movable(i) => {
                    self.board.select(None);
                    self.swap(s, i);
                }
                Some(_) => self.board.select(None),
            },
            Action::Swap(a, b) => {
                self.board.select(None);
                self.swap(a, b);
            }
            Action::Cancel => self.board.select(None),
        }
    }

    fn swap(self: &Rc<Self>, a: usize, b: usize) {
        let changed = self.game.borrow_mut().swap(a, b);
        if changed {
            self.after_change(Some(b));
        }
    }

    fn step(self: &Rc<Self>, f: fn(&mut Game) -> Option<Swap>) {
        if self.solved.get() {
            return;
        }
        let swap = f(&mut self.game.borrow_mut());
        if let Some(s) = swap {
            self.after_change(Some(s.b));
        }
    }

    fn after_change(self: &Rc<Self>, focus: Option<usize>) {
        self.hint_label.set_label("");
        self.board.select(None);
        self.board.set_hint(None);
        {
            let g = self.game.borrow();
            self.board.set_board(&g.board, &g.marks());
        }
        if let Some(i) = focus.filter(|_| self.board.widget.focus_child().is_some()) {
            self.board.focus_cell(i);
        }
        self.update_subtitle();
        self.refresh_actions();
        if self.game.borrow().is_solved() {
            self.on_solved();
        }
    }

    fn hint(self: &Rc<Self>) {
        if self.solved.get() {
            return;
        }
        let (mark, text) = {
            let mut g = self.game.borrow_mut();
            let Some(h) = g.hint() else { return };
            let place = |i: usize| {
                let (r, c) = g.size.row_col(i);
                format!("row {}, column {}", r + 1, c + 1)
            };
            let letter = |i: usize| g.board[i].to_uppercase().collect::<String>();
            let text = if h.mutual {
                format!(
                    "Swap the {} in {} with the {} in {}. Both will be in place.",
                    letter(h.source),
                    place(h.source),
                    letter(h.target),
                    place(h.target),
                )
            } else {
                format!(
                    "The {} in {} belongs in {}.",
                    letter(h.source),
                    place(h.source),
                    place(h.target),
                )
            };
            g.note_hint(h.target);
            (
                HintMark {
                    target: h.target,
                    source: h.source,
                },
                text,
            )
        };
        self.board.select(None);
        self.board.set_hint(Some(mark));
        self.hint_label.set_label(&text);
        self.update_badge();
    }

    fn update_badge(&self) {
        let n = if self.awaiting.get() {
            0
        } else {
            self.game.borrow().hints
        };
        self.hint_badge.set_label(&n.to_string());
        self.hint_badge.set_visible(n > 0);
        let label = if n > 0 {
            format!("Hint, {n} used")
        } else {
            "Hint".to_string()
        };
        self.hint_button
            .update_property(&[gtk::accessible::Property::Label(&label)]);
    }

    fn on_solved(self: &Rc<Self>) {
        self.solved.set(true);
        self.timer.borrow_mut().stop();
        self.board.set_hint(None);
        self.refresh_actions();
        let swaps = self.game.borrow().swaps();
        {
            let g = self.game.borrow();
            let now = glib::DateTime::now_utc().map_or(0, |d| d.to_unix());
            let record = Record {
                seed: g.seed,
                language: g.seed.language,
                size: g.size,
                time_ms: self.timer.borrow().elapsed().as_millis() as u64,
                swaps: swaps as u32,
                hints: g.hints,
                completed: now,
            };
            let mut p = self.progress.borrow_mut();
            p.completed.insert(g.key.clone(), record);
            p.save();
        }
        storage::save_current(None);
        let weak = Rc::downgrade(self);
        self.board.pulse(move || {
            let Some(w) = weak.upgrade() else { return };
            w.show_chooser(
                "Solved!",
                &format!(
                    "Solved in {}. Choose a size for the next puzzle.",
                    swaps_text(swaps)
                ),
            );
        });
    }

    fn save(&self) {
        {
            let mut s = self.settings.borrow_mut();
            s.maximized = self.window.is_maximized();
            if !s.maximized {
                s.window_width = self.window.default_width();
                s.window_height = self.window.default_height();
            }
            s.save();
        }
        if self.awaiting.get() {
        } else if self.solved.get() {
            storage::save_current(None);
        } else {
            let ms = self.timer.borrow().elapsed().as_millis() as u64;
            storage::save_current(Some(&self.game.borrow().save(ms)));
        }
    }
}
