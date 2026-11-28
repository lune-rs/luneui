//! Split button (`widget.split-button`): a button with a second small part at its right edge that
//! asks for a menu, as a profile picker's "+" with an arrow or a commit button with its options.
//!
//! Two looks from one [`SplitButton`]: joined (`gap` 0, the default: one borderless shape that
//! takes the button kind's fill when either part is hovered, pressed or `open`, and a second hover
//! level on the part the pointer is over) and separate segments (`gap` above 0: each part is a
//! button of its kind on its own rect, as a primary commit button with a 4 px gap). The widget
//! reports the arrow's rect in [`SplitButtonResponse::menu`] and never opens a menu (D292): the
//! app opens it with [`Ui::menu_lines`](crate::ui::Ui::menu_lines) at [`menu_place`]. With no
//! `menu` the arrow is hidden and the widget is exactly [`Ui::icon_button`] or [`Ui::button_with`].

use std::hash::Hash;

use super::button::{
    ButtonKind, ButtonLook, ButtonOptions, ButtonState, Content, FOCUS, HOVER, ICON_GAP, ICON_SIZE,
    IconButtonExtras, button_width_with, paint_content,
};
use super::label;
use super::menu::MenuPlace;
use super::popover::{PlaceAlign, Side};
use crate::access::{Action, Node, Role, State};
use crate::color::Rgba;
use crate::icon;
use crate::input::{FocusEvent, Key, NamedKey};
use crate::paint::{Painter, Rect};
use crate::text::joined_text;
use crate::ui::{Response, Sense, Ui, WidgetId};

/// The default width of the arrow part.
pub const ARROW_WIDTH: f32 = 16.0;
/// The default size of the arrow's chevron.
pub const ARROW_GLYPH: f32 = 12.0;
/// The gap between the arrow and the menu [`menu_place`] opens.
const MENU_GAP: f32 = 4.0;
/// The button's horizontal padding either side of a label.
const PADDING: f32 = 16.0;
/// Slack on the label's room: [`width`] adds the padding to the measured label, so taking it off
/// again can come back a rounding error short, and a label that fits exactly must not be cut.
const FIT_SLACK: f32 = 0.01;

/// A split button: what the main part shows, whether the arrow is there and how the two parts
/// look. Build it with [`Self::icon`] or [`Self::labelled`] and the `with_*` methods.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct SplitButton<'a> {
    /// The main part's glyph: alone for an icon button, before the label otherwise.
    pub glyph: Option<&'a str>,
    /// The glyph's size when it is alone (a labelled glyph is [`ICON_SIZE`]).
    pub glyph_size: f32,
    /// The main part's label; empty makes it an icon-only part.
    pub label: &'a str,
    /// The main part's accessible name; empty is the label.
    pub name: &'a str,
    /// The arrow's accessible name. `None` hides the arrow: the widget is then the plain button.
    pub menu: Option<&'a str>,
    /// The button kind of both parts.
    pub kind: ButtonKind,
    /// The gap between the parts: 0 is the joined look, above 0 the separate segments.
    pub gap: f32,
    /// The arrow part's width.
    pub arrow_width: f32,
    /// The arrow chevron's size.
    pub arrow_glyph: f32,
    /// The corner radius; `None` is `Theme::item_radius`.
    pub radius: Option<f32>,
    /// The glyph, label and chevron colour; `None` is the kind's label colour.
    pub color: Option<Rgba>,
    /// The menu is open: the arrow rests on the hover fill and its node is expanded.
    pub open: bool,
    /// The menu opens upward: the chevron points up.
    pub opens_up: bool,
    /// `false` disables the main part only; the arrow keeps working.
    pub main_enabled: bool,
}

impl<'a> SplitButton<'a> {
    /// An icon-only main part showing `glyph`, named `name`, with no arrow yet.
    #[must_use]
    pub fn icon(glyph: &'a str, name: &'a str) -> Self {
        Self {
            glyph: Some(glyph),
            name,
            ..Self::base()
        }
    }

    /// A main part showing `label`, with no arrow yet.
    #[must_use]
    pub fn labelled(label: &'a str) -> Self {
        Self {
            label,
            ..Self::base()
        }
    }

    fn base() -> Self {
        Self {
            glyph: None,
            glyph_size: ICON_SIZE,
            label: "",
            name: "",
            menu: None,
            kind: ButtonKind::Ghost,
            gap: 0.0,
            arrow_width: ARROW_WIDTH,
            arrow_glyph: ARROW_GLYPH,
            radius: None,
            color: None,
            open: false,
            opens_up: false,
            main_enabled: true,
        }
    }

    /// The same button with `glyph` before its label.
    #[must_use]
    pub fn with_glyph(mut self, glyph: &'a str) -> Self {
        self.glyph = Some(glyph);
        self
    }

    /// The same button with a lone glyph of `size` px.
    #[must_use]
    pub fn with_glyph_size(mut self, size: f32) -> Self {
        self.glyph_size = size;
        self
    }

    /// The same button with the arrow shown, named `name`.
    #[must_use]
    pub fn with_menu(mut self, name: &'a str) -> Self {
        self.menu = Some(name);
        self
    }

    /// The same button of `kind`.
    #[must_use]
    pub fn with_kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }

    /// The same button with `gap` px between its parts (0: joined).
    #[must_use]
    pub fn with_gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// The same button with an arrow part `width` px wide.
    #[must_use]
    pub fn with_arrow_width(mut self, width: f32) -> Self {
        self.arrow_width = width;
        self
    }

    /// The same button with a chevron of `size` px.
    #[must_use]
    pub fn with_arrow_glyph(mut self, size: f32) -> Self {
        self.arrow_glyph = size;
        self
    }

    /// The same button with corner radius `radius`.
    #[must_use]
    pub fn with_radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius);
        self
    }

    /// The same button with its glyph, label and chevron in `color`.
    #[must_use]
    pub fn with_color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// The same button with the open state set or cleared.
    #[must_use]
    pub fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The same button with the menu opening upward (the chevron up) or downward.
    #[must_use]
    pub fn with_opens_up(mut self, opens_up: bool) -> Self {
        self.opens_up = opens_up;
        self
    }

    /// The same button with its main part enabled or not.
    #[must_use]
    pub fn with_main_enabled(mut self, enabled: bool) -> Self {
        self.main_enabled = enabled;
        self
    }
}

/// What [`Ui::split_button`] reports.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SplitButtonResponse {
    /// The main part's response; its `clicked` is the activation, as `main_clicked`.
    pub main: Response,
    /// The arrow's response; `None` with the arrow hidden. Its `clicked` is the activation (click,
    /// Enter or Space); Alt+Down opens the menu without setting it.
    pub arrow: Option<Response>,
    /// The main part was activated: a pointer click, Enter or Space while focused, or the
    /// accessibility default action.
    pub main_clicked: bool,
    /// The arrow's rect when the app should open the menu: an arrow click (pointer or the
    /// accessibility default action), Enter or Space on the focused arrow, or Alt+Down with either
    /// part focused. Never set with the arrow hidden.
    pub menu: Option<Rect>,
    /// The main part's rect.
    pub main_rect: Rect,
    /// The arrow's rect; `None` with the arrow hidden.
    pub arrow_rect: Option<Rect>,
}

/// Where the menu of a split button whose arrow is at `anchor` opens: below (above when
/// `opens_up`), its right edge on the arrow's, 4 px away; [`place`](super::popover::place) flips
/// it by room. Pass it as [`MenuOptions::place`](super::menu::MenuOptions::place).
pub fn menu_place(anchor: Rect, opens_up: bool) -> MenuPlace {
    MenuPlace::Anchor {
        rect: anchor,
        side: if opens_up { Side::Top } else { Side::Bottom },
        align: PlaceAlign::End,
        gap: MENU_GAP,
    }
}

/// The width `b` needs at `height`: an icon-only main part is `height` wide, a labelled one is the
/// button's width for its label and glyph; the arrow adds `gap + arrow_width` when `menu` is set.
pub fn width<H: Copy + PartialEq>(p: &mut Painter<'_, H>, b: &SplitButton<'_>, height: f32) -> f32 {
    let main = if b.label.is_empty() {
        height
    } else {
        let options = ButtonOptions {
            kind: b.kind,
            small: false,
            icon: b.glyph,
        };
        button_width_with(p, b.label, &options)
    };
    if b.menu.is_some() {
        main + b.gap + b.arrow_width
    } else {
        main
    }
}

/// `text` cut to fit a main part `part_w` wide (its padding and glyph taken off) through
/// [`Painter::elide`]; `None` when it fits as it is.
fn elided_label(
    p: &mut Painter<'_, WidgetId>,
    text: &str,
    glyph: Option<&str>,
    part_w: f32,
) -> Option<String> {
    let t = p.theme;
    let spec = label(&t, text, t.fg_primary);
    let glyph_w = glyph.map_or(0.0, |g| {
        p.measure(&icon::glyph(g, ICON_SIZE, t.fg_primary)).0 + ICON_GAP
    });
    let cut = p.elide(&spec, part_w - 2.0 * PADDING - glyph_w + FIT_SLACK);
    (cut != spec).then(|| joined_text(&cut))
}

/// Takes an Alt+Down press for `id` (plain Alt: Shift is allowed, Control and Command are not).
fn take_alt_down(ui: &mut Ui<'_>, id: WidgetId) -> bool {
    let mut taken = false;
    for (index, event) in ui.focus_events(id) {
        let FocusEvent::Key {
            key: Key::Named(NamedKey::ArrowDown),
            modifiers,
            ..
        } = event
        else {
            continue;
        };
        if modifiers.alt && !modifiers.control && !modifiers.logo {
            ui.consume_focus_event(index);
            taken = true;
        }
    }
    taken
}

/// The state of a part for [`ButtonLook::of`].
fn state_of(r: &Response) -> ButtonState {
    ButtonState {
        hovered: r.hovered,
        pressed: r.pressed,
        focus_visible: r.focus_visible,
    }
}

impl Ui<'_> {
    /// A split button under `key` in `rect`: the main part and, when `b.menu` is set, the arrow
    /// part at the right edge. Two tab stops (the main part, then the arrow), each a
    /// `Role::Button` node; the arrow's is `Expanded` while `b.open`. It reports the main part's
    /// click in `main_clicked` and the arrow's rect in `menu` (see [`SplitButtonResponse`]) and
    /// never opens the menu itself. With `b.menu` unset it is exactly [`Ui::icon_button`] (no
    /// label) or [`Ui::button_with`] (a label), under the same ids, so showing the arrow later
    /// keeps the main part's focus and animation. A label wider than its part is cut with an
    /// ellipsis.
    pub fn split_button(
        &mut self,
        key: impl Hash,
        rect: Rect,
        b: &SplitButton<'_>,
    ) -> SplitButtonResponse {
        let t = *self.theme();
        let radius = b.radius.unwrap_or(t.item_radius);
        let name = if b.name.is_empty() { b.label } else { b.name };
        let (main_rect, arrow_rect) = match b.menu {
            Some(_) => {
                let arrow = Rect::new(rect.right() - b.arrow_width, rect.y, b.arrow_width, rect.h);
                (
                    Rect::new(rect.x, rect.y, rect.w - b.arrow_width - b.gap, rect.h),
                    Some(arrow),
                )
            }
            None => (rect, None),
        };
        let cut = if b.label.is_empty() {
            None
        } else {
            elided_label(self.painter(), b.label, b.glyph, main_rect.w)
        };
        let text = cut.as_deref().unwrap_or(b.label);
        let content = if b.label.is_empty() {
            Content::Glyph {
                glyph: b.glyph.unwrap_or(""),
                size: b.glyph_size,
            }
        } else {
            Content::Label {
                text,
                icon: b.glyph,
            }
        };

        let (Some(menu_name), Some(arrow_rect)) = (b.menu, arrow_rect) else {
            let main = self.with_enabled(b.main_enabled, |ui| {
                ui.button_inner_colored(
                    key,
                    rect,
                    radius,
                    content,
                    b.kind,
                    name,
                    (b.color, Sense::CLICK_FOCUS),
                    &IconButtonExtras::default(),
                )
            });
            return SplitButtonResponse {
                main_clicked: main.clicked,
                main,
                arrow: None,
                menu: None,
                main_rect,
                arrow_rect: None,
            };
        };

        // Both parts register before anything is drawn, main first: that is the tab order.
        let id = self.id(key);
        let arrow_id = id.with("arrow");
        let (main, mut main_clicked, mut asked) = self.with_enabled(b.main_enabled, |ui| {
            let m = ui.interact(id, main_rect, Sense::CLICK_FOCUS);
            let keyed = ui.activation_keys(id, m.enabled, &[NamedKey::Enter, NamedKey::Space]);
            let alt = take_alt_down(ui, id);
            (m, keyed, alt)
        });
        main_clicked |= main.clicked;
        let arrow = self.interact(arrow_id, arrow_rect, Sense::CLICK_FOCUS);
        let arrow_keyed =
            self.activation_keys(arrow_id, arrow.enabled, &[NamedKey::Enter, NamedKey::Space]);
        asked |= take_alt_down(self, arrow_id);
        let menu = (arrow.clicked || arrow_keyed || (asked && arrow.enabled)).then_some(arrow_rect);

        // The fills.
        let (ms, as_) = (state_of(&main), state_of(&arrow));
        let kind_look = |state| ButtonLook::of(&t, b.kind, state);
        let clear = [0, 0, 0, 0];
        let (main_fill, arrow_fill);
        if b.gap == 0.0 {
            // Joined: the whole shape takes the hover fill of the kind when anything is hovered,
            // pressed or open, and the part the pointer is on takes a second hover level.
            let any = ms.hovered || ms.pressed || as_.hovered || as_.pressed || b.open;
            let whole_state = ButtonState {
                hovered: any,
                ..ButtonState::default()
            };
            let whole = self.animate_color(id.with("fill"), kind_look(whole_state).fill, &HOVER);
            let level = |state: ButtonState, on: bool| {
                if state.pressed {
                    t.surface_active
                } else if state.hovered || on {
                    t.surface_hover
                } else {
                    clear
                }
            };
            let part = level(ms, false);
            let arrow_part = level(as_, b.open);
            main_fill = self.animate_color(id.with("part"), part, &HOVER);
            arrow_fill = self.animate_color(arrow_id.with("fill"), arrow_part, &HOVER);
            let p = self.painter();
            if whole[3] > 0 {
                p.fill(rect, radius, whole);
            }
            if main_fill[3] > 0 {
                p.fill_radii(main_rect, [radius, 0.0, 0.0, radius], main_fill);
            }
            if arrow_fill[3] > 0 {
                p.fill_radii(arrow_rect, [0.0, radius, radius, 0.0], arrow_fill);
            }
        } else {
            // Separate: each part is a button of the kind on its own rect.
            let target = kind_look(ms).fill;
            main_fill = self.animate_color(id.with("fill"), target, &HOVER);
            // Open, the arrow rests on the hover fill.
            let target = if b.open && !as_.hovered && !as_.pressed {
                t.surface_hover
            } else {
                kind_look(as_).fill
            };
            arrow_fill = self.animate_color(arrow_id.with("fill"), target, &HOVER);
            let p = self.painter();
            if arrow_fill[3] > 0 {
                p.fill(arrow_rect, radius, arrow_fill);
            }
        }

        // The content, the focus ring and the node of each part. The fills are drawn: the parts
        // paint with a clear fill, and no part scales when pressed.
        let main_look = kind_look(ms);
        let ink = b.color.unwrap_or(main_look.label);
        let main_ring = self.animate_f32(id.with("ring"), main_look.ring, &FOCUS);
        let separate_fill = (b.gap != 0.0).then_some(main_fill);
        self.with_enabled(b.main_enabled, |ui| {
            if let Some(fill) = separate_fill {
                if fill[3] > 0 {
                    ui.painter().fill(main_rect, radius, fill);
                }
            }
            let look = ButtonLook {
                fill: clear,
                label: ink,
                scale: 1.0,
                ring: main_ring,
            };
            paint_content(ui.painter(), main_rect, radius, content, &look);
            let mut node = Node::new(id, Role::Button, name, main_rect);
            if main.enabled {
                node.states.insert(State::Focusable);
                node.actions.insert(Action::Default);
            } else {
                node.states.insert(State::Disabled);
            }
            ui.node(node);
        });

        let arrow_look = kind_look(as_);
        let arrow_ink = b.color.unwrap_or(arrow_look.label);
        let arrow_ring = self.animate_f32(arrow_id.with("ring"), arrow_look.ring, &FOCUS);
        let chevron = Content::Glyph {
            glyph: if b.opens_up {
                icon::CHEVRON_UP
            } else {
                icon::CHEVRON_DOWN
            },
            size: b.arrow_glyph,
        };
        let look = ButtonLook {
            fill: clear,
            label: arrow_ink,
            scale: 1.0,
            ring: arrow_ring,
        };
        paint_content(self.painter(), arrow_rect, radius, chevron, &look);
        let mut node = Node::new(arrow_id, Role::Button, menu_name, arrow_rect);
        if b.open {
            node.states.insert(State::Expanded);
        }
        if arrow.enabled {
            node.states.insert(State::Focusable);
            node.actions.insert(Action::Default);
        } else {
            node.states.insert(State::Disabled);
        }
        self.node(node);

        // `clicked` of each part means "activated", keys included, as with the arrow hidden.
        let (mut main, mut arrow) = (main, arrow);
        main.clicked = main_clicked;
        arrow.clicked |= arrow_keyed;
        SplitButtonResponse {
            main,
            arrow: Some(arrow),
            main_clicked,
            menu,
            main_rect,
            arrow_rect: Some(arrow_rect),
        }
    }
}
