//! The `radio-group` page: a live group (window mode, the bench and the mid-transition scenes) and
//! a specimen sheet of every state painted through the public look (D16).

use lune_ui::input::NamedKey;
use lune_ui::motion::MotionTier;
use lune_ui::paint::{Rect, Xform};
use lune_ui::ui::Ui;
use lune_ui::widgets::radio_group::{RadioChoice, RadioLook, RadioOption, RadioState, paint};

use super::{card, heading, on_card};
use crate::page::Stage;
use crate::page::{Ev, Expect, Page, PageKind, PageState, Step, UiPage, UiScene};
use crate::showcase::knobs::Knobs;

pub(crate) static PAGE: Page = Page {
    id: "radio-group",
    title: "Radio group",
    kind: PageKind::Ui(UiPage {
        state: live,
        scenes: SCENES,
        bench: BENCH,
    }),
};

fn live() -> Box<dyn PageState> {
    Box::new(Live {
        selected: 1,
        first_label: "Compact".to_owned(),
        fourth_enabled: false,
    })
}

fn specimens() -> Box<dyn PageState> {
    Box::new(Specimens)
}

fn described() -> Box<dyn PageState> {
    Box::new(Described)
}

/// The card's content corner (the card sits at (10, 34), the content 24 px inside it).
const X: f32 = 34.0;
const Y: f32 = 58.0;
/// The live group's top left and width; rows are 28 high.
const GROUP: Rect = Rect::new(X, Y + 24.0, 260.0, 0.0);

/// The centre of live row `i`.
const fn row(i: usize) -> (f32, f32) {
    (GROUP.x + 130.0, GROUP.y + 28.0 * i as f32 + 14.0)
}

/// A group of four: the last option is disabled. The knobs set the choice, the first label and
/// whether the last option is enabled.
struct Live {
    selected: u64,
    first_label: String,
    fourth_enabled: bool,
}

impl PageState for Live {
    fn draw(&mut self, ui: &mut Ui<'_>, stage: &Stage) {
        let card = card(ui, stage, "Radio group");
        let (ox, oy) = (card.x + 24.0, card.y + 24.0);
        heading(ui, "RADIO GROUP", ox, oy);
        let options = [
            RadioOption {
                key: 1,
                label: &self.first_label,
                enabled: true,
            },
            RadioOption {
                key: 2,
                label: "Comfortable",
                enabled: true,
            },
            RadioOption {
                key: 3,
                label: "Spacious",
                enabled: true,
            },
            RadioOption {
                key: 4,
                label: "Custom (unavailable)",
                enabled: self.fourth_enabled,
            },
        ];
        ui.radio_group(
            "group",
            on_card(card, GROUP),
            &options,
            &mut self.selected,
            "Density",
        );
    }

    fn knobs(&mut self, ui: &mut Ui<'_>, panel: &mut Knobs<'_>) {
        let mut selected = self.selected as f32;
        if panel.number(ui, "Selected", &mut selected, (1.0, 4.0, 1.0)) {
            self.selected = selected.round() as u64;
        }
        panel.text(ui, "First label", &mut self.first_label);
        panel.toggle(ui, "Last enabled", &mut self.fourth_enabled);
    }
}

/// Every state, each drawn from a [`RadioState`] through `paint`.
struct Specimens;

impl PageState for Specimens {
    fn draw(&mut self, ui: &mut Ui<'_>, stage: &Stage) {
        let card = card(ui, stage, "Radio group states");
        let (ox, oy) = (card.x + 24.0, card.y + 24.0);
        heading(ui, "RADIO STATES", ox, oy);
        let theme = *ui.theme();
        let off = RadioState::default();
        let on = RadioState {
            selected: true,
            ..off
        };
        let cases = [
            ("Unselected", off, false),
            ("Selected", on, false),
            (
                "Hover",
                RadioState {
                    hovered: true,
                    ..off
                },
                false,
            ),
            (
                "Selected, focus-visible",
                RadioState {
                    focus_visible: true,
                    ..on
                },
                false,
            ),
            ("Disabled", off, true),
            ("Disabled, selected", on, true),
        ];
        for (i, (name, state, disabled)) in cases.into_iter().enumerate() {
            let r = Rect::new(ox, oy + 24.0 + i as f32 * 32.0, 260.0, 28.0);
            let look = RadioLook::of(&theme, state);
            let p = ui.painter();
            if disabled {
                p.push_xform(Xform {
                    origin: (0.0, 0.0),
                    scale: 1.0,
                    dx: 0.0,
                    dy: 0.0,
                    alpha: 0.4,
                });
            }
            paint(p, r, name, &look);
            if disabled {
                p.pop_xform();
            }
        }
    }
}

/// Choices with a description line under the title: the middle one is plain, the last disabled.
struct Described;

impl PageState for Described {
    fn draw(&mut self, ui: &mut Ui<'_>, stage: &Stage) {
        let card = card(ui, stage, "Radio group described");
        let (ox, oy) = (card.x + 24.0, card.y + 24.0);
        heading(ui, "RADIO DESCRIBED", ox, oy);
        let choices = [
            RadioChoice::new(1, "Compact").with_description("Fits the narrow layout"),
            RadioChoice::new(2, "Comfortable"),
            RadioChoice::new(3, "Spacious")
                .with_description("Needs the wide layout")
                .with_enabled(false),
        ];
        let mut selected = 1;
        ui.radio_group_with(
            "described",
            on_card(card, GROUP),
            &choices,
            &mut selected,
            "Density",
        );
    }
}

const SCENES: &[UiScene] = &[
    UiScene {
        id: "radio-group-states",
        scale: 2.0,
        tier: MotionTier::Full,
        state: specimens,
        script: &[],
        capture_ms: 0,
        expect: Expect::Settled,
    },
    UiScene {
        id: "radio-group-described",
        scale: 2.0,
        tier: MotionTier::Full,
        state: described,
        script: &[],
        capture_ms: 0,
        expect: Expect::Settled,
    },
    // The pointer enters row 2, then clicks at 200 ms: the fill is `fast` (180 ms), half way at
    // 90 ms.
    UiScene {
        id: "radio-select-mid",
        scale: 2.0,
        tier: MotionTier::Full,
        state: live,
        script: &[
            Step {
                at_ms: 0,
                events: &[Ev::PointerAt(row(2).0, row(2).1)],
            },
            Step {
                at_ms: 200,
                events: &[Ev::Click],
            },
        ],
        capture_ms: 290,
        expect: Expect::Moving,
    },
    // Hover is `instant` (120 ms): half way at 60 ms.
    UiScene {
        id: "radio-hover-mid",
        scale: 2.0,
        tier: MotionTier::Full,
        state: live,
        script: &[Step {
            at_ms: 0,
            events: &[Ev::PointerAt(row(2).0, row(2).1)],
        }],
        capture_ms: 60,
        expect: Expect::Moving,
    },
    // Tab focuses the group's stop, the selected row; the ring is `fast`: half way at 90 ms.
    UiScene {
        id: "radio-focus-mid",
        scale: 2.0,
        tier: MotionTier::Full,
        state: live,
        script: &[Step {
            at_ms: 0,
            events: &[Ev::Tab],
        }],
        capture_ms: 90,
        expect: Expect::Moving,
    },
];

/// What the bench replays: hover, click, Tab, the arrows and Space.
const BENCH: &[Step] = &[
    Step {
        at_ms: 0,
        events: &[Ev::PointerAt(row(1).0, row(1).1)],
    },
    Step {
        at_ms: 200,
        events: &[Ev::Click],
    },
    Step {
        at_ms: 400,
        events: &[Ev::Key(NamedKey::ArrowDown)],
    },
    Step {
        at_ms: 600,
        events: &[Ev::Key(NamedKey::ArrowDown)],
    },
    Step {
        at_ms: 800,
        events: &[Ev::Key(NamedKey::ArrowUp)],
    },
    Step {
        at_ms: 1000,
        events: &[Ev::Tab],
    },
];
