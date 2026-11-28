//! The `split-button` page: the Split button component (`widget.split-button`). A focal button
//! plays the app (its arrow opens a menu of marked profiles, a pick or a dismissal closes it); the
//! knobs pick its look. The other rows show the icon-only "+", the arrow hidden and the separate
//! primary look.

use lune_ui::icon;
use lune_ui::input::{Modifiers, NamedKey};
use lune_ui::motion::MotionTier;
use lune_ui::paint::Rect;
use lune_ui::ui::Ui;
use lune_ui::widgets::button::ButtonKind;
use lune_ui::widgets::menu::{MenuItem, MenuItemExtras, MenuLine, MenuMark, MenuOptions, MenuRow};
use lune_ui::widgets::split_button::{SplitButton, menu_place, width};

use super::{caption, card, heading};
use crate::page::Stage;
use crate::page::{Ev, Expect, Page, PageKind, PageState, Step, UiPage, UiScene};
use crate::showcase::knobs::Knobs;

pub(crate) static PAGE: Page = Page {
    id: "split-button",
    title: "Split button",
    kind: PageKind::Ui(UiPage {
        state: sheet,
        scenes: SCENES,
        bench: &[],
    }),
};

fn sheet() -> Box<dyn PageState> {
    Box::new(Sheet::new(Layout::Sheet))
}

fn open() -> Box<dyn PageState> {
    Box::new(Sheet {
        open: true,
        ..Sheet::new(Layout::Sheet)
    })
}

fn open_up() -> Box<dyn PageState> {
    Box::new(Sheet {
        open: true,
        up: true,
        look: SEPARATE,
        ..Sheet::new(Layout::Low)
    })
}

fn footer() -> Box<dyn PageState> {
    Box::new(Sheet::new(Layout::Footer))
}

/// How far the focal button lies from the card's inner edge: the menu's right edge is on the
/// arrow's, so the button sits far enough in for the menu's width to fit inside the card.
const FOCAL_X: f32 = 200.0;

const JOINED: usize = 0;
const SEPARATE: usize = 1;
const HIDDEN: usize = 2;

/// Which arrangement the page draws.
#[derive(Clone, Copy, PartialEq)]
enum Layout {
    /// The focal button with the other rows beside it.
    Sheet,
    /// The focal button alone near the stage's bottom edge.
    Low,
    /// A labelled ghost button with an up arrow in a part narrower than its label.
    Footer,
}

struct Sheet {
    layout: Layout,
    /// The focal button's look: [`JOINED`], [`SEPARATE`] or [`HIDDEN`].
    look: usize,
    /// The menu is open.
    open: bool,
    /// The menu opens upward.
    up: bool,
}

impl Sheet {
    fn new(layout: Layout) -> Self {
        Sheet {
            layout,
            look: JOINED,
            open: false,
            up: false,
        }
    }
}

/// The profile colours and letters of the menu.
const PROFILES: [(&str, &str, [u8; 4]); 3] = [
    ("Work", "W", [0x3B, 0x82, 0xF6, 0xFF]),
    ("Personal", "P", [0x22, 0xA5, 0x5E, 0xFF]),
    ("Staging", "S", [0xE0, 0x8A, 0x1E, 0xFF]),
];

/// A section label, the profiles with their marks, a separator and a plain item.
fn menu_lines() -> [MenuLine<'static>; 6] {
    let entry = |(text, letter, color): (&'static str, &'static str, [u8; 4])| {
        MenuLine::Entry(
            MenuItem {
                text,
                ..MenuItem::default()
            },
            MenuItemExtras::new().with_mark(MenuMark::swatch(color).with_letter(letter)),
        )
    };
    [
        MenuLine::Section("NEW TAB IN"),
        entry(PROFILES[0]),
        entry(PROFILES[1]),
        entry(PROFILES[2]),
        MenuLine::Row(MenuRow::Separator),
        MenuLine::Row(MenuRow::Item {
            glyph: Some(icon::GEAR),
            text: "Manage profiles",
            shortcut: "",
        }),
    ]
}

impl PageState for Sheet {
    fn draw(&mut self, ui: &mut Ui<'_>, stage: &Stage) {
        let card = card(ui, stage, "Split button");
        let (x, y) = (card.x + 24.0, card.y + 24.0);
        heading(ui, "SPLIT BUTTON", x, y);
        let focal = match self.layout {
            Layout::Sheet => {
                caption(ui, "Focal button (the knob)", x, y + 30.0);
                Rect::new(x + FOCAL_X, y + 24.0, 0.0, 28.0)
            }
            Layout::Low => {
                let area = stage.area(ui);
                Rect::new(x + FOCAL_X, area.bottom() - 72.0, 0.0, 32.0)
            }
            Layout::Footer => {
                self.footer(ui, x, y);
                return;
            }
        };
        // The focal button first: it holds the first two tab stops.
        self.focal(ui, focal);
        if self.layout == Layout::Sheet {
            // Beside the focal button on a wide stage, under it on a narrow one.
            if card.w > 600.0 {
                self.rows(ui, x + 360.0, y);
            } else {
                self.rows(ui, x, y + 72.0);
            }
        }
    }

    /// The knobs: the focal button's look, the chevron's direction and the menu. The open menu
    /// last: an open menu is dismissed by a press outside it.
    fn knobs(&mut self, ui: &mut Ui<'_>, panel: &mut Knobs<'_>) {
        panel.choice(
            ui,
            "Look",
            &["Joined", "Separate", "Arrow hidden"],
            &mut self.look,
        );
        panel.toggle(ui, "Opens up", &mut self.up);
        panel.toggle(ui, "Menu open", &mut self.open);
    }
}

impl Sheet {
    /// The focal button at `at` (its width is the button's own), and its menu while open.
    fn focal(&mut self, ui: &mut Ui<'_>, at: Rect) {
        let separate = self.look == SEPARATE;
        let b = SplitButton::labelled(if separate { "Commit" } else { "Open" })
            .with_open(self.open && self.look != HIDDEN)
            .with_opens_up(self.up);
        let b = match self.look {
            HIDDEN => b,
            SEPARATE => b
                .with_menu("Commit options")
                .with_kind(ButtonKind::Primary)
                .with_gap(4.0)
                .with_arrow_width(32.0),
            _ => b.with_menu("Choose a profile"),
        };
        let height = at.h;
        let w = width(ui.painter(), &b, height);
        let rect = Rect::new(at.x, at.y, w, height);
        let r = ui.split_button("focal", rect, &b);
        if r.menu.is_some() {
            self.open = true;
        }
        let (Some(arrow), true) = (r.arrow_rect, self.open) else {
            return;
        };
        let options = MenuOptions {
            place: menu_place(arrow, self.up),
            anchor_id: r.arrow.map(|a| a.id),
            name: "Profiles",
        };
        let m = ui.menu_lines("menu", &menu_lines(), &options);
        if m.picked.is_some() || m.dismissed {
            self.open = false;
        }
    }

    /// The icon-only "+", the arrow hidden, and the separate primary look, in a column.
    fn rows(&mut self, ui: &mut Ui<'_>, x: f32, y: f32) {
        caption(ui, "Icon only, joined", x, y + 24.0);
        let plus = SplitButton::icon(icon::ADD, "New tab").with_menu("New tab menu");
        let w = width(ui.painter(), &plus, 28.0);
        ui.split_button("plus", Rect::new(x + 160.0, y + 18.0, w, 28.0), &plus);

        caption(ui, "Arrow hidden", x, y + 72.0);
        let plain_icon = SplitButton::icon(icon::ADD, "New tab");
        ui.split_button(
            "plain-icon",
            Rect::new(x + 160.0, y + 66.0, 28.0, 28.0),
            &plain_icon,
        );
        let plain = SplitButton::labelled("Open");
        let w = width(ui.painter(), &plain, 28.0);
        ui.split_button("plain", Rect::new(x + 200.0, y + 66.0, w, 28.0), &plain);

        caption(ui, "Separate, primary", x, y + 121.0);
        let commit = SplitButton::labelled("Commit")
            .with_menu("Commit options")
            .with_kind(ButtonKind::Primary)
            .with_gap(4.0)
            .with_arrow_width(32.0);
        let w = width(ui.painter(), &commit, 32.0);
        ui.split_button("commit", Rect::new(x + 160.0, y + 112.0, w, 32.0), &commit);
    }

    /// A labelled ghost button with an up arrow in the muted colour, in a part narrower than its
    /// label needs: the label ends in an ellipsis.
    fn footer(&mut self, ui: &mut Ui<'_>, x: f32, y: f32) {
        caption(ui, "A label wider than its part", x, y + 24.0);
        let muted = ui.theme().fg_muted;
        let b = SplitButton::labelled("Terminal profile: Work")
            .with_menu("Profiles")
            .with_color(muted)
            .with_opens_up(true);
        let full = width(ui.painter(), &b, 28.0);
        let rect = Rect::new(x, y + 48.0, full * 0.7, 28.0);
        ui.split_button("footer", rect, &b);
    }
}

const ALT: Modifiers = Modifiers {
    shift: false,
    control: false,
    alt: true,
    logo: false,
};

const MAIN: &[&str] = &["focal"];
const ARROW: &[&str] = &["focal", "arrow"];

const SCENES: &[UiScene] = &[
    UiScene {
        id: "split-button-default",
        scale: 2.0,
        tier: MotionTier::Full,
        state: sheet,
        script: &[],
        capture_ms: 400,
        expect: Expect::Settled,
    },
    UiScene {
        id: "split-button-hover-main",
        scale: 2.0,
        tier: MotionTier::Full,
        state: sheet,
        script: &[Step {
            at_ms: 100,
            events: &[Ev::PointerOver(MAIN)],
        }],
        capture_ms: 600,
        expect: Expect::Settled,
    },
    UiScene {
        id: "split-button-hover-arrow",
        scale: 2.0,
        tier: MotionTier::Full,
        state: sheet,
        script: &[Step {
            at_ms: 100,
            events: &[Ev::PointerOver(ARROW)],
        }],
        capture_ms: 600,
        expect: Expect::Settled,
    },
    // The arrow is open and the menu hangs under it, right edges together.
    UiScene {
        id: "split-button-open",
        scale: 2.0,
        tier: MotionTier::Full,
        state: open,
        script: &[],
        capture_ms: 500,
        expect: Expect::Settled,
    },
    // The separate look near the stage's bottom: the chevron points up, the menu is above.
    UiScene {
        id: "split-button-open-up",
        scale: 2.0,
        tier: MotionTier::Full,
        state: open_up,
        script: &[],
        capture_ms: 500,
        expect: Expect::Settled,
    },
    UiScene {
        id: "split-button-footer",
        scale: 2.0,
        tier: MotionTier::Full,
        state: footer,
        script: &[],
        capture_ms: 400,
        expect: Expect::Settled,
    },
    // Tab to the button, Tab to its arrow, then Alt+Down: the menu opens.
    UiScene {
        id: "split-button-keyboard",
        scale: 2.0,
        tier: MotionTier::Full,
        state: sheet,
        script: &[
            Step {
                at_ms: 100,
                events: &[Ev::Tab],
            },
            Step {
                at_ms: 200,
                events: &[Ev::Tab],
            },
            Step {
                at_ms: 300,
                events: &[Ev::KeyMod(NamedKey::ArrowDown, ALT)],
            },
            // Frames for the menu to open and the keyboard highlight to land.
            Step {
                at_ms: 500,
                events: &[],
            },
            Step {
                at_ms: 700,
                events: &[],
            },
        ],
        capture_ms: 1000,
        expect: Expect::Settled,
    },
];
