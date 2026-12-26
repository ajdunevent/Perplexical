use crate::paint::{self, Tile};
use adw::prelude::*;
use perplexical::core::generator::Seed;
use perplexical::core::score::Mark;

pub fn play_seed(parent: &impl IsA<gtk::Widget>, play: impl Fn(Seed) + 'static) {
    let entry = gtk::Entry::builder()
        .placeholder_text("1-en-S-0123456789abcdef")
        .activates_default(true)
        .build();
    entry.update_property(&[gtk::accessible::Property::Label("Seed")]);
    let dialog = adw::AlertDialog::builder()
        .heading("Play Seed")
        .body("Enter a puzzle seed.")
        .extra_child(&entry)
        .close_response("cancel")
        .default_response("play")
        .build();
    dialog.add_response("cancel", "_Cancel");
    dialog.add_response("play", "_Play");
    dialog.set_response_appearance("play", adw::ResponseAppearance::Suggested);
    dialog.set_response_enabled("play", false);
    let d = dialog.downgrade();
    entry.connect_changed(move |e| {
        if let Some(d) = d.upgrade() {
            d.set_response_enabled("play", e.text().parse::<Seed>().is_ok());
        }
    });
    let e = entry.clone();
    dialog.connect_response(Some("play"), move |_, _| {
        if let Ok(seed) = e.text().parse() {
            play(seed);
        }
    });
    dialog.present(Some(parent));
    entry.grab_focus();
}

pub fn puzzle_info(parent: &impl IsA<gtk::Widget>, seed: Seed) {
    let label = gtk::Label::builder()
        .label(seed.to_string())
        .selectable(true)
        .css_classes(["monospace", "title-4"])
        .build();
    let dialog = adw::AlertDialog::builder()
        .heading("Puzzle Info")
        .body(format!(
            "{} puzzle in {}. Share this seed to let someone play the same puzzle.",
            seed.size.name(),
            seed.language.name()
        ))
        .extra_child(&label)
        .close_response("close")
        .build();
    dialog.add_response("close", "_Close");
    dialog.add_response("copy", "C_opy Seed");
    let parent_widget = parent.clone().upcast::<gtk::Widget>();
    dialog.connect_response(Some("copy"), move |_, _| {
        parent_widget.clipboard().set_text(&seed.to_string());
    });
    dialog.present(Some(parent));
}

/// A short row of tiles, drawn the way the board draws them.
fn example(
    word: &'static str,
    marks: &'static [Option<Mark>],
    anchors: &'static [usize],
) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::builder()
        .content_width(260)
        .content_height(52)
        .halign(gtk::Align::Center)
        .build();
    area.set_draw_func(move |w, cr, width, height| {
        let size = f64::from(height);
        let x0 = (f64::from(width) - size * word.chars().count() as f64) / 2.0;
        for (k, letter) in word.chars().enumerate() {
            let tile = Tile::new(letter, marks[k], anchors.contains(&k));
            paint::draw_tile(w, cr, (x0 + k as f64 * size, 0.0), size, &tile);
        }
    });
    area.set_accessible_role(gtk::AccessibleRole::Img);
    area
}

pub fn how_to_play(parent: &impl IsA<gtk::Widget>) {
    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .margin_start(18)
        .margin_end(18)
        .margin_top(6)
        .margin_bottom(24)
        .build();
    let para = |text: &str| {
        gtk::Label::builder()
            .label(text)
            .wrap(true)
            .xalign(0.0)
            .build()
    };
    content.append(&para(
        "Every full row and every full column spells a word, but the letters are mixed up. Put them back in order using as few swaps as possible.",
    ));
    content.append(&para(
        "Drag a letter onto another to swap them. You can also tap one letter to pick it up and tap a second to swap the two.",
    ));
    content.append(&para(
        "Pick the language of the words under Language in the main menu. Accents are left off, as in a crossword.",
    ));
    use Mark::{Absent, Correct, Present};
    type Example = (
        &'static str,
        &'static str,
        &'static [Option<Mark>],
        &'static [usize],
        &'static str,
    );
    let examples: [Example; 3] = [
        (
            "A solid green tile is in its right place. Those with a dot cannot be moved.",
            "trace",
            &[
                Some(Correct),
                Some(Correct),
                Some(Correct),
                Some(Correct),
                Some(Correct),
            ],
            &[0, 4],
            "TRACE, every letter on a solid tile.",
        ),
        (
            "A yellow ringed tile belongs somewhere else in the same column or row.",
            "tcare",
            &[
                Some(Correct),
                Some(Present),
                Some(Correct),
                Some(Present),
                Some(Correct),
            ],
            &[0, 4],
            "T, C, A, R, E. C and R are ringed; the rest are solid.",
        ),
        (
            "A plain tile doesn’t belong anywhere in its column or row.",
            "tsace",
            &[
                Some(Correct),
                Some(Absent),
                Some(Correct),
                Some(Correct),
                Some(Correct),
            ],
            &[0, 4],
            "T, S, A, C, E. S is on a plain tile; the rest are solid.",
        ),
    ];
    for (text, word, marks, anchors, alt) in examples {
        content.append(&para(text));
        let a = example(word, marks, anchors);
        a.update_property(&[gtk::accessible::Property::Label(alt)]);
        content.append(&a);
    }
    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .child(&content)
        .build();
    let view = adw::ToolbarView::new();
    view.add_top_bar(&adw::HeaderBar::new());
    view.set_content(Some(&scroller));
    let dialog = adw::Dialog::builder()
        .title("How to Play")
        .content_width(420)
        .child(&view)
        .build();
    dialog.present(Some(parent));
}

pub fn about(parent: &impl IsA<gtk::Widget>) {
    let about = adw::AboutDialog::builder()
        .application_name("Perplexical")
        .application_icon(crate::APP_ID)
        .developer_name("Perplexical contributors")
        .version(env!("CARGO_PKG_VERSION"))
        .website("https://dev.dunevent.net/aj/Perplexical")
        .issue_url("https://dev.dunevent.net/aj/Perplexical/issues")
        .license_type(gtk::License::Gpl30)
        .copyright("© 2026 Perplexical contributors")
        .build();
    about.add_acknowledgement_section(
        Some("Based On"),
        &["Gridle by Bill Farmer https://github.com/billthefarmer/gridle"],
    );
    about.add_link("Donate", "https://dunevent.net/donate");
    about.present(Some(parent));
}

pub fn shortcuts(parent: &impl IsA<gtk::Window>) {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<interface>
  <object class="GtkShortcutsWindow" id="shortcuts">
    <property name="modal">true</property>
    <child>
      <object class="GtkShortcutsSection">
        <child>
          <object class="GtkShortcutsGroup">
            <property name="title">Board</property>
            <child><object class="GtkShortcutsShortcut"><property name="title">Move between spaces</property><property name="accelerator">Left Right Up Down</property></object></child>
            <child><object class="GtkShortcutsShortcut"><property name="title">Pick up a letter, or swap it with the one picked up</property><property name="accelerator">space Return</property></object></child>
            <child><object class="GtkShortcutsShortcut"><property name="title">Put the letter down</property><property name="accelerator">Escape</property></object></child>
          </object>
        </child>
        <child>
          <object class="GtkShortcutsGroup">
            <property name="title">Game</property>
            <child><object class="GtkShortcutsShortcut"><property name="title">Undo</property><property name="accelerator">&lt;Control&gt;z</property></object></child>
            <child><object class="GtkShortcutsShortcut"><property name="title">Redo</property><property name="accelerator">&lt;Control&gt;&lt;Shift&gt;z</property></object></child>
            <child><object class="GtkShortcutsShortcut"><property name="title">Hint</property><property name="accelerator">&lt;Control&gt;h</property></object></child>
            <child><object class="GtkShortcutsShortcut"><property name="title">Restart</property><property name="accelerator">&lt;Control&gt;r</property></object></child>
            <child><object class="GtkShortcutsShortcut"><property name="title">New puzzle</property><property name="accelerator">&lt;Control&gt;n</property></object></child>
          </object>
        </child>
        <child>
          <object class="GtkShortcutsGroup">
            <property name="title">General</property>
            <child><object class="GtkShortcutsShortcut"><property name="title">How to play</property><property name="accelerator">F1</property></object></child>
            <child><object class="GtkShortcutsShortcut"><property name="title">Keyboard shortcuts</property><property name="accelerator">&lt;Control&gt;question</property></object></child>
            <child><object class="GtkShortcutsShortcut"><property name="title">Quit</property><property name="accelerator">&lt;Control&gt;q</property></object></child>
          </object>
        </child>
      </object>
    </child>
  </object>
</interface>"#;
    let builder = gtk::Builder::from_string(xml);
    let w: gtk::ShortcutsWindow = builder.object("shortcuts").unwrap();
    w.set_transient_for(Some(parent));
    w.present();
}
