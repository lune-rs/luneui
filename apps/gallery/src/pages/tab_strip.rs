//! The `tab-strip` page: the strip over a card, with the page playing the app. It owns the list and
//! the active tab, applies every [`TabEvent`], and crossfades the card's body on an activation
//! ([`CONTENT_SWAP`]): the strip only reports it.
//!
//! Titles are short, so every tab is the 108 px minimum and a scene can aim the pointer by number:
//! tab `i` starts at `TAB_X + i * 113`. Tabs are found by coordinates because a tab's id comes from
//! its key, which no string path names.

use lune_ui::access::Action;
use lune_ui::icon;
use lune_ui::input::NamedKey;
use lune_ui::lunegit_dark::THEME;
use lune_ui::motion::{MotionTier, Time};
use lune_ui::near_black;
use lune_ui::paint::Rect;
use lune_ui::text::{Spec, Style};
use lune_ui::ui::Ui;
use lune_ui::widgets::menu::{MenuItem, MenuItemExtras, MenuLine, MenuMark, MenuOptions, MenuRow};
use lune_ui::widgets::split_button::menu_place;
use lune_ui::widgets::tab_strip::{
    BusyCue, CONTENT_SWAP, GAP, HEIGHT, MIN_WIDTH, Tab, TabEvent, TabKey, TabStripExtras,
    TabStripOptions,
};
use lune_ui::widgets::tone::Tone;

use super::card;
use crate::page::Stage;
use crate::page::{Ev, Expect, Page, PageKind, PageState, Step, UiPage, UiScene};
use crate::showcase::knobs::{Knobs, TONES, tone_names};

pub(crate) static PAGE: Page = Page {
    id: "tab-strip",
    title: "Tab strip",
    kind: PageKind::Ui(UiPage {
        state: live,
        scenes: SCENES,
        bench: BENCH,
    }),
};

/// The inner card's offset in the page's card, and its size.
const INSET: f32 = 24.0;
const CARD_W: f32 = 720.0;
const CARD_H: f32 = 300.0;
/// The header's darker band, punched out by the outline. The toolkit's look has no token for it:
/// the header layer is a material of the preset, so the app chooses it (D131). Under the
/// near-black glass the band is a lighter wash instead (`near_black::HEADER_TINT`).
const HEADER_TINT: [u8; 4] = [0x00, 0x00, 0x00, 0x24];

/// The inner card's top-left corner in the window: the page card's, plus [`INSET`].
const TOP: f32 = 34.0 + INSET;
const LEFT: f32 = 10.0 + INSET;
const TAB_STEP: f32 = MIN_WIDTH + GAP;
const MID_Y: f32 = TOP + HEIGHT / 2.0;

/// The middle of tab `i` at scroll offset 0.
const fn tab_mid(i: usize) -> f32 {
    LEFT + i as f32 * TAB_STEP + MIN_WIDTH / 2.0
}

/// One tab of the page's list.
#[derive(Debug, Clone)]
struct Item {
    key: u64,
    title: String,
    progress: Option<Tone>,
}

impl Item {
    fn new(key: u64, title: &str) -> Self {
        Item {
            key,
            title: title.to_owned(),
            progress: None,
        }
    }
}

/// The app's side of the strip.
struct Demo {
    items: Vec<Item>,
    active: Option<u64>,
    next: u64,
    panel_focused: bool,
    busy: Option<BusyCue>,
    tone: Tone,
    /// The header's darker band.
    tint: bool,
    /// The tab the open context menu is for, and where it opened (window space). The strip opens
    /// no menu: it reports `context`, and the page builds its own with `Ui::menu`.
    menu: Option<(TabKey, (f32, f32))>,
    /// The tabs that ask for attention (the strip draws the cue on the inactive ones).
    cued: Vec<u64>,
    /// The time at which tab 2's cue turns on, once: the pop scene's script has no input that
    /// does it.
    cue_at: Option<Time>,
    /// The new-tab button shows its arrow.
    new_menu: bool,
    /// The new-tab menu is open, at this rect (the arrow, or the whole button after a secondary
    /// click on the "+"): the strip only reports the request.
    new_open: Option<Rect>,
    /// The tabs' leading marks (a profile's colour and letter).
    marks: Vec<(TabKey, MenuMark<'static>)>,
}

/// What a row of the page's tab menu does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pick {
    Close,
    CloseOthers,
    CloseAll,
    Rename,
    Duplicate,
}

/// A profile's mark for tabs 1 to 4: two swatches with a letter, an empty mark (no colour chosen)
/// and a swatch with no letter.
fn profile_marks() -> Vec<(TabKey, MenuMark<'static>)> {
    vec![
        (
            TabKey(1),
            MenuMark::swatch([0x3B, 0x82, 0xF6, 0xFF]).with_letter("W"),
        ),
        (TabKey(2), MenuMark::empty().with_letter("?")),
        (TabKey(3), MenuMark::swatch([0x22, 0xA5, 0x5E, 0xFF])),
        (
            TabKey(4),
            MenuMark::swatch([0xE0, 0x8A, 0x1E, 0xFF]).with_letter("S"),
        ),
    ]
}

fn numbered(n: u64) -> Vec<Item> {
    (1..=n).map(|k| Item::new(k, &format!("Tab {k}"))).collect()
}

impl Demo {
    fn new(items: Vec<Item>, active: Option<u64>) -> Self {
        let next = items.iter().map(|i| i.key).max().unwrap_or(0) + 1;
        Demo {
            items,
            active,
            next,
            panel_focused: true,
            busy: None,
            tone: Tone::Neutral,
            tint: true,
            menu: None,
            cued: Vec::new(),
            cue_at: None,
            new_menu: false,
            new_open: None,
            marks: Vec::new(),
        }
    }

    fn apply(&mut self, event: TabEvent) {
        match event {
            TabEvent::Activate(k) => self.active = Some(k.0),
            TabEvent::Close(k) => self.close(k),
            TabEvent::New => {
                let key = self.next;
                self.next += 1;
                self.items.push(Item::new(key, &format!("Tab {key}")));
                self.active = Some(key);
            }
            TabEvent::Reorder { from, to } => {
                let item = self.items.remove(from);
                self.items.insert(to, item);
            }
        }
    }

    /// The open menu: its rows are the page's own, with icons (no two draw the same shape); a pick
    /// runs the page's handling, and the menu closes on a pick, a dismissal or its tab's removal.
    fn tab_menu(&mut self, ui: &mut Ui<'_>) {
        let Some((key, at)) = self.menu else {
            return;
        };
        if !self.items.iter().any(|i| i.key == key.0) {
            self.menu = None;
            return;
        }
        let item = |glyph: Option<&'static str>, text| MenuRow::Item {
            glyph,
            text,
            shortcut: "",
        };
        let mut rows = Vec::new();
        let mut picks = Vec::new();
        // Close is for a closable tab: here every tab is.
        for (pick, row) in [
            (Pick::Close, item(Some(icon::CLOSE), "Close")),
            (
                Pick::CloseOthers,
                item(Some(icon::CLOSE_ALL), "Close Others"),
            ),
            (Pick::CloseAll, item(Some(icon::CLEAR_ALL), "Close All")),
        ] {
            picks.push(Some(pick));
            rows.push(row);
        }
        picks.push(None);
        rows.push(MenuRow::Separator);
        for (pick, row) in [
            (Pick::Rename, item(Some(icon::EDIT), "Rename\u{2026}")),
            (Pick::Duplicate, item(None, "Duplicate Tab")),
        ] {
            picks.push(Some(pick));
            rows.push(row);
        }
        let response = ui.menu("tab-menu", &rows, at);
        if let Some(pick) = response
            .picked
            .and_then(|i| picks.get(i).copied().flatten())
        {
            match pick {
                Pick::Close => self.close(key),
                Pick::CloseOthers => {
                    self.items.retain(|i| i.key == key.0);
                    self.active = Some(key.0);
                }
                Pick::CloseAll => {
                    self.items.clear();
                    self.active = None;
                }
                // The page holds no names to edit and no state to copy.
                Pick::Rename | Pick::Duplicate => {}
            }
        }
        if response.picked.is_some() || response.dismissed {
            self.menu = None;
        }
    }

    /// The new-tab menu under the arrow while it is open: a section label and profiles with their
    /// marks. A pick or a dismissal closes it; the page opens no tab for a pick.
    fn new_tab_menu(&mut self, ui: &mut Ui<'_>) {
        let Some(arrow) = self.new_open else {
            return;
        };
        let profile = |text, letter, color| {
            MenuLine::Entry(
                MenuItem {
                    text,
                    ..MenuItem::default()
                },
                MenuItemExtras::new().with_mark(MenuMark::swatch(color).with_letter(letter)),
            )
        };
        let lines = [
            MenuLine::Section("NEW TAB IN"),
            profile("Work", "W", [0x3B, 0x82, 0xF6, 0xFF]),
            profile("Personal", "P", [0x22, 0xA5, 0x5E, 0xFF]),
            profile("Staging", "S", [0xE0, 0x8A, 0x1E, 0xFF]),
            MenuLine::Row(MenuRow::Separator),
            MenuLine::Row(MenuRow::Item {
                glyph: Some(icon::GEAR),
                text: "Manage profiles",
                shortcut: "",
            }),
        ];
        let options = MenuOptions {
            place: menu_place(arrow, false),
            anchor_id: None,
            name: "New tab in",
        };
        let response = ui.menu_lines("new-tab-menu", &lines, &options);
        if response.picked.is_some() || response.dismissed {
            self.new_open = None;
        }
    }

    fn close(&mut self, k: TabKey) {
        let Some(at) = self.items.iter().position(|i| i.key == k.0) else {
            return;
        };
        self.items.remove(at);
        if self.active == Some(k.0) {
            let next = at.min(self.items.len().saturating_sub(1));
            self.active = self.items.get(next).map(|i| i.key);
        }
    }

    /// The body: each tab's text at its own opacity, so an activation crossfades.
    fn body(&self, ui: &mut Ui<'_>, rect: Rect) {
        for item in &self.items {
            let shown = self.active == Some(item.key);
            let id = ui.id(("body", item.key));
            let alpha = ui.animate_f32(id, if shown { 1.0 } else { 0.0 }, &CONTENT_SWAP);
            if alpha <= 0.0 {
                continue;
            }
            let c = THEME.fg_secondary;
            let color = [c[0], c[1], c[2], (f32::from(c[3]) * alpha).round() as u8];
            let spec = Spec::plain(
                format!("The body of {}", item.title),
                Style::ui(THEME.font_base, color),
            );
            ui.painter().text_centered(&spec, rect);
        }
    }
}

impl PageState for Demo {
    fn draw(&mut self, ui: &mut Ui<'_>, stage: &Stage) {
        let page = card(ui, stage, "Tab strip");
        let inner = Rect::new(page.x + INSET, page.y + INSET, CARD_W, CARD_H);
        let strip = Rect::new(inner.x, inner.y, inner.w, HEIGHT);
        let tabs: Vec<Tab<'_>> = self
            .items
            .iter()
            .map(|i| Tab {
                key: TabKey(i.key),
                title: &i.title,
                closable: true,
                progress: i.progress,
            })
            .collect();
        let header_tint = if ui.theme().glass == near_black::GLASS {
            near_black::HEADER_TINT
        } else {
            HEADER_TINT
        };
        let opts = TabStripOptions {
            active: self.active.map(TabKey),
            panel_focused: self.panel_focused,
            busy: self.busy,
            busy_tone: self.tone,
            card: inner,
            name: "Sessions",
            header_tint: self.tint.then_some(header_tint),
        };
        if self.cue_at.is_some_and(|at| ui.time() >= at) {
            self.cue_at = None;
            self.cued.push(2);
        }
        let cued: Vec<TabKey> = self.cued.iter().map(|k| TabKey(*k)).collect();
        let extras = TabStripExtras::new()
            .with_attention(&cued)
            .with_marks(&self.marks);
        let extras = if self.new_menu {
            extras
                .with_new_menu("New tab menu")
                .with_new_menu_open(self.new_open.is_some())
        } else {
            extras
        };
        let report = ui.tab_strip_report("strip", strip, &tabs, &opts, &extras);
        if let Some(arrow) = report.new_menu {
            self.new_open = Some(arrow);
        }
        // A secondary click on the "+": the page opens the same profile menu under the button.
        if let Some(button) = report.new_context {
            self.new_open = Some(button);
        }
        let response = report.response;
        for event in response.events {
            self.apply(event);
        }
        if let Some((key, rect)) = response.context {
            // Where the pointer is when it is over the tab, else under the tab's left edge (a
            // show-menu action from assistive technology).
            let at = ui
                .pointer_pos()
                .filter(|q| rect.contains(*q))
                .unwrap_or((rect.x, rect.bottom()));
            self.menu = Some((key, at));
        }
        self.tab_menu(ui);
        self.new_tab_menu(ui);
        let body = Rect::new(inner.x, inner.y + HEIGHT, inner.w, inner.h - HEIGHT);
        self.body(ui, body);
    }

    fn knobs(&mut self, ui: &mut Ui<'_>, panel: &mut Knobs<'_>) {
        panel.toggle(ui, "Panel focused", &mut self.panel_focused);
        panel.toggle(ui, "Header tint", &mut self.tint);
        panel.toggle(ui, "New-tab menu", &mut self.new_menu);
        let mut marks = !self.marks.is_empty();
        if panel.toggle(ui, "Tab marks", &mut marks) {
            self.marks = if marks { profile_marks() } else { Vec::new() };
        }
        let cues = [
            ("None", None),
            ("Sweep", Some(BusyCue::Sweep)),
            ("Comet", Some(BusyCue::Comet)),
            ("Breath", Some(BusyCue::Breath)),
        ];
        let mut attention = self.cued.contains(&2);
        if panel.toggle(ui, "Attention cue (Tab 2)", &mut attention) {
            self.cued.retain(|k| *k != 2);
            if attention {
                self.cued.push(2);
            }
        }
        let names: Vec<&str> = cues.iter().map(|(n, _)| *n).collect();
        let mut at = cues.iter().position(|(_, c)| *c == self.busy).unwrap_or(0);
        if panel.choice(ui, "Busy cue", &names, &mut at) {
            self.busy = cues[at].1;
        }
        let mut tone = TONES.iter().position(|(_, t)| *t == self.tone).unwrap_or(0);
        if panel.choice(ui, "Busy tone", &tone_names(), &mut tone) {
            self.tone = TONES[tone].1;
        }
    }
}

fn three() -> Demo {
    Demo::new(numbered(3), Some(2))
}

fn live() -> Box<dyn PageState> {
    let mut demo = Demo::new(numbered(5), Some(2));
    demo.items[3].progress = Some(Tone::Neutral);
    Box::new(demo)
}

fn rest() -> Box<dyn PageState> {
    Box::new(three())
}

fn unfocused() -> Box<dyn PageState> {
    Box::new(Demo {
        panel_focused: false,
        ..three()
    })
}

fn progress() -> Box<dyn PageState> {
    let mut demo = three();
    demo.items[0].progress = Some(Tone::Neutral);
    demo.items[1].progress = Some(Tone::Err);
    demo.items[2].progress = Some(Tone::Warn);
    Box::new(demo)
}

fn busy(cue: BusyCue) -> Box<dyn PageState> {
    Box::new(Demo {
        busy: Some(cue),
        ..three()
    })
}

fn busy_sweep() -> Box<dyn PageState> {
    busy(BusyCue::Sweep)
}

fn busy_comet() -> Box<dyn PageState> {
    busy(BusyCue::Comet)
}

fn busy_breath() -> Box<dyn PageState> {
    busy(BusyCue::Breath)
}

/// Twelve tabs, the first active: scrolled 105 px, 3 px of it show at the left edge, too few for
/// a notch.
fn overflow() -> Box<dyn PageState> {
    Box::new(Demo::new(numbered(12), Some(1)))
}

fn long_title() -> Box<dyn PageState> {
    let mut items = numbered(3);
    items[1].title =
        "A title far longer than the widest tab the strip will ever draw for it".to_owned();
    Box::new(Demo::new(items, Some(2)))
}

/// Four tabs, the first active, every one marked: the active one draws nothing; the others draw
/// the dot with a short title, a long closable title (elided sooner) and a shining title (the
/// band stays, the dot alone is the cue).
fn attention() -> Box<dyn PageState> {
    let mut items = numbered(4);
    items[2].title = "A title far longer than the room a cued tab leaves for it".to_owned();
    items[3].progress = Some(Tone::Neutral);
    let mut demo = Demo::new(items, Some(1));
    demo.cued = vec![1, 2, 3, 4];
    Box::new(demo)
}

/// Tab 2's cue turns on at 100 ms.
fn attention_pop() -> Box<dyn PageState> {
    Box::new(Demo {
        cue_at: Some(Time::from_millis(100)),
        ..Demo::new(numbered(3), Some(1))
    })
}

/// Three tabs with the new-tab arrow shown.
fn new_menu() -> Box<dyn PageState> {
    Box::new(Demo {
        new_menu: true,
        ..three()
    })
}

/// Twelve tabs with the arrow: the button is pinned at the right end, 14 px wider.
fn new_menu_overflow() -> Box<dyn PageState> {
    Box::new(Demo {
        new_menu: true,
        ..Demo::new(numbered(12), Some(1))
    })
}

/// Four tabs, the first active, each titled to show the mark's room: a swatch with a letter, an
/// empty mark, one tab with none and a cued tab with a swatch (the dot, the mark, the title).
fn marks() -> Box<dyn PageState> {
    let mut items = numbered(4);
    items[0].title = "Work shell".to_owned();
    items[1].title = "Personal shell".to_owned();
    items[2].title = "Scratch pad".to_owned();
    items[3].title = "Staging deploy".to_owned();
    let mut marks = profile_marks();
    marks.remove(2);
    Box::new(Demo {
        marks,
        cued: vec![4],
        ..Demo::new(items, Some(1))
    })
}

/// Three marked tabs, the "+" right-clicked: the page opens its profile menu under the button.
fn new_context() -> Box<dyn PageState> {
    let mut marks = profile_marks();
    marks.truncate(3);
    Box::new(Demo { marks, ..three() })
}

fn empty() -> Box<dyn PageState> {
    Box::new(Demo::new(Vec::new(), None))
}

fn dragged() -> Box<dyn PageState> {
    Box::new(Demo::new(numbered(3), Some(1)))
}

/// Tab 1's press, 40 px into it.
const PRESS: Step = Step {
    at_ms: 0,
    events: &[Ev::PointerAt(LEFT + 40.0, MID_Y), Ev::Press],
};
/// The 4 px move that crosses the threshold.
const CROSS: Step = Step {
    at_ms: 10,
    events: &[Ev::PointerAt(LEFT + 44.0, MID_Y)],
};
/// Tab 1's left edge at 150: nearest slot 1, between tabs 2 and 3.
const FAR: Step = Step {
    at_ms: 20,
    events: &[Ev::PointerAt(LEFT + 44.0 + 150.0, MID_Y)],
};
const RELEASE: Step = Step {
    at_ms: 300,
    events: &[Ev::Release],
};

const HOVER_THIRD: Step = Step {
    at_ms: 0,
    events: &[Ev::PointerAt(tab_mid(2), MID_Y)],
};

/// The new-tab button's arrow, by id: the strip's scope, the button, its arrow part.
const NEW_ARROW_PATH: &[&str] = &["strip", "new", "arrow"];
/// The "+" part of the same button.
const NEW_BUTTON_PATH: &[&str] = &["strip", "new"];

const SCENES: &[UiScene] = &[
    // The new-tab button with its arrow, at rest.
    UiScene {
        id: "tab-strip-new-menu",
        scale: 2.0,
        tier: MotionTier::Full,
        state: new_menu,
        script: &[],
        capture_ms: 0,
        expect: Expect::Settled,
    },
    UiScene {
        id: "tab-strip-new-menu-hover-arrow",
        scale: 2.0,
        tier: MotionTier::Full,
        state: new_menu,
        script: &[Step {
            at_ms: 100,
            events: &[Ev::PointerOver(NEW_ARROW_PATH)],
        }],
        capture_ms: 600,
        expect: Expect::Settled,
    },
    // A click on the arrow: the page opens its menu under it, the arrow stays in its open fill.
    UiScene {
        id: "tab-strip-new-menu-open",
        scale: 2.0,
        tier: MotionTier::Full,
        state: new_menu,
        script: &[
            Step {
                at_ms: 100,
                events: &[Ev::PointerOver(NEW_ARROW_PATH)],
            },
            Step {
                at_ms: 200,
                events: &[Ev::Click],
            },
            Step {
                at_ms: 500,
                events: &[],
            },
            Step {
                at_ms: 700,
                events: &[],
            },
        ],
        capture_ms: 1100,
        expect: Expect::Settled,
    },
    UiScene {
        id: "tab-strip-new-menu-overflow",
        scale: 2.0,
        tier: MotionTier::Full,
        state: new_menu_overflow,
        script: &[],
        capture_ms: 600,
        expect: Expect::Settled,
    },
    // A mark before each title: a swatch with a letter, an empty one, none, and a cued tab's
    // dot, mark and title.
    UiScene {
        id: "tab-strip-marks",
        scale: 2.0,
        tier: MotionTier::Full,
        state: marks,
        script: &[],
        capture_ms: 0,
        expect: Expect::Settled,
    },
    // A secondary click on the "+" (the show-menu action): the strip reports `new_context` and the
    // page opens its profile menu under the button.
    UiScene {
        id: "tab-strip-new-context",
        scale: 2.0,
        tier: MotionTier::Full,
        state: new_context,
        script: &[
            Step {
                at_ms: 100,
                events: &[Ev::Access(NEW_BUTTON_PATH, Action::ShowMenu)],
            },
            Step {
                at_ms: 500,
                events: &[],
            },
            Step {
                at_ms: 700,
                events: &[],
            },
        ],
        capture_ms: 1100,
        expect: Expect::Settled,
    },
    UiScene {
        id: "tab-strip-rest",
        scale: 2.0,
        tier: MotionTier::Full,
        state: rest,
        script: &[],
        capture_ms: 0,
        expect: Expect::Settled,
    },
    // Hovered and settled, with the tooltip's 800 ms still to run.
    UiScene {
        id: "tab-strip-hover",
        scale: 2.0,
        tier: MotionTier::Full,
        state: rest,
        script: &[HOVER_THIRD],
        capture_ms: 300,
        expect: Expect::Waiting,
    },
    UiScene {
        id: "tab-strip-unfocused",
        scale: 2.0,
        tier: MotionTier::Full,
        state: unfocused,
        script: &[],
        capture_ms: 0,
        expect: Expect::Settled,
    },
    // Phase 1/6 of the 1800 ms shine: the band is entering each title from the left.
    UiScene {
        id: "tab-strip-progress",
        scale: 2.0,
        tier: MotionTier::Full,
        state: progress,
        script: &[],
        capture_ms: 300,
        expect: Expect::Waiting,
    },
    // Phase 1/2: the band's centre is on each title's centre.
    UiScene {
        id: "tab-strip-shine-mid",
        scale: 2.0,
        tier: MotionTier::Full,
        state: progress,
        script: &[],
        capture_ms: 900,
        expect: Expect::Waiting,
    },
    // Phase 0.25 of the 2400 ms loop.
    UiScene {
        id: "tab-strip-busy-sweep",
        scale: 2.0,
        tier: MotionTier::Full,
        state: busy_sweep,
        script: &[],
        capture_ms: 600,
        expect: Expect::Waiting,
    },
    UiScene {
        id: "tab-strip-busy-comet",
        scale: 2.0,
        tier: MotionTier::Full,
        state: busy_comet,
        script: &[],
        capture_ms: 600,
        expect: Expect::Waiting,
    },
    // The brightest point of the 1800 ms breath.
    UiScene {
        id: "tab-strip-busy-breath",
        scale: 2.0,
        tier: MotionTier::Full,
        state: busy_breath,
        script: &[],
        capture_ms: 900,
        expect: Expect::Waiting,
    },
    UiScene {
        id: "tab-strip-overflow",
        scale: 2.0,
        tier: MotionTier::Full,
        state: overflow,
        script: &[
            Step {
                at_ms: 0,
                events: &[Ev::PointerAt(tab_mid(3), MID_Y)],
            },
            Step {
                at_ms: 10,
                events: &[Ev::Scroll {
                    x: 0.0,
                    y: -105.0,
                    precise: true,
                }],
            },
            Step {
                at_ms: 300,
                events: &[Ev::PointerAt(LEFT + 300.0, TOP + 200.0)],
            },
        ],
        capture_ms: 600,
        expect: Expect::Settled,
    },
    UiScene {
        id: "tab-strip-long-title",
        scale: 2.0,
        tier: MotionTier::Full,
        state: long_title,
        script: &[],
        capture_ms: 0,
        expect: Expect::Settled,
    },
    // The shine's phase 1/6; the active tab (1) has no dot.
    UiScene {
        id: "tab-strip-attention",
        scale: 2.0,
        tier: MotionTier::Full,
        state: attention,
        script: &[],
        capture_ms: 300,
        expect: Expect::Waiting,
    },
    // Half of the 350 ms pop, from the frame the cue turned on at 100 ms.
    UiScene {
        id: "tab-strip-attention-pop",
        scale: 2.0,
        tier: MotionTier::Full,
        state: attention_pop,
        script: &[
            Step {
                at_ms: 0,
                events: &[],
            },
            Step {
                at_ms: 100,
                events: &[],
            },
        ],
        capture_ms: 275,
        expect: Expect::Moving,
    },
    UiScene {
        id: "tab-strip-empty",
        scale: 2.0,
        tier: MotionTier::Full,
        state: empty,
        script: &[],
        capture_ms: 0,
        expect: Expect::Settled,
    },
    UiScene {
        id: "tab-strip-dragging",
        scale: 2.0,
        tier: MotionTier::Full,
        state: dragged,
        script: &[PRESS, CROSS, FAR],
        capture_ms: 400,
        expect: Expect::Settled,
    },
    // Half of `instant`.
    UiScene {
        id: "tab-strip-hover-fade",
        scale: 2.0,
        tier: MotionTier::Full,
        state: rest,
        script: &[HOVER_THIRD],
        capture_ms: 60,
        expect: Expect::Moving,
    },
    // Half of `fast`, from the frame the neighbours started.
    UiScene {
        id: "tab-strip-slide",
        scale: 2.0,
        tier: MotionTier::Full,
        state: dragged,
        script: &[PRESS, CROSS, FAR],
        capture_ms: 110,
        expect: Expect::Moving,
    },
    // Half of `fast` after the release.
    UiScene {
        id: "tab-strip-settle",
        scale: 2.0,
        tier: MotionTier::Full,
        state: dragged,
        script: &[PRESS, CROSS, FAR, RELEASE],
        capture_ms: 390,
        expect: Expect::Moving,
    },
    // Half of `base` after the activation.
    UiScene {
        id: "tab-strip-content-swap",
        scale: 2.0,
        tier: MotionTier::Full,
        state: rest,
        script: &[Step {
            at_ms: 0,
            events: &[Ev::PointerAt(tab_mid(2), MID_Y), Ev::Click],
        }],
        capture_ms: 125,
        expect: Expect::Moving,
    },
    // Half of `fast` after the strip first draws the new active key: the click frame draws the old
    // key (the page applies the activation after the strip), the empty step at 16 ms is that first
    // frame (progress 0), and 90 ms later the notch is half way between the two tabs.
    UiScene {
        id: "tab-strip-switch-mid",
        scale: 2.0,
        tier: MotionTier::Full,
        state: rest,
        script: &[
            Step {
                at_ms: 0,
                events: &[Ev::PointerAt(tab_mid(2), MID_Y), Ev::Click],
            },
            Step {
                at_ms: 16,
                events: &[],
            },
        ],
        capture_ms: 106,
        expect: Expect::Moving,
    },
];

/// Hover, a click on each end, keys, a drag and a drop.
const BENCH: &[Step] = &[
    Step {
        at_ms: 0,
        events: &[Ev::PointerAt(tab_mid(2), MID_Y), Ev::Click],
    },
    Step {
        at_ms: 200,
        events: &[Ev::Key(NamedKey::ArrowLeft)],
    },
    Step {
        at_ms: 400,
        events: &[Ev::PointerAt(tab_mid(0), MID_Y), Ev::Press],
    },
    Step {
        at_ms: 420,
        events: &[Ev::PointerAt(tab_mid(0) + 4.0, MID_Y)],
    },
    Step {
        at_ms: 440,
        events: &[Ev::PointerAt(tab_mid(0) + 150.0, MID_Y)],
    },
    Step {
        at_ms: 700,
        events: &[Ev::Release],
    },
];
