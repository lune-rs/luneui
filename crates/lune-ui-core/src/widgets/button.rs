//! Button control and its label width.
//!
//! The pattern every widget follows (D2):
//! 1. [`ButtonLook`], plain data for the continuous look of one frame, and [`ButtonLook::of`], the
//!    look a discrete [`ButtonState`] settles to;
//! 2. [`paint`], which draws a look (specimen sheets call it directly);
//! 3. [`button`], the Painter-API function: the discrete look, `paint`, then the hit region;
//! 4. [`Ui::button`], which interacts, animates each field of the look toward its settled value
//!    through the rows of [`HOVER`], [`PRESS`] and [`FOCUS`], paints and emits the semantic node.
//!
//! At rest the animated look equals `ButtonLook::of`, so the `Ui` draws exactly what `button` does.

use std::hash::Hash;

use super::focus_ring::{self, RingKind};
use super::label;
use crate::access::{Action, Node, Role, State};
use crate::color::Rgba;
use crate::icon;
use crate::input::NamedKey;
use crate::motion::{Kind, Motion};
use crate::paint::{Painter, Rect, Xform};
use crate::text::{Spec, Style};
use crate::theme::Theme;
use crate::ui::{Response, Sense, Ui, WidgetId};

/// The press scale about the rect's centre.
pub const PRESS_SCALE: f32 = 0.98;

/// A small button's height, corner radius and horizontal padding.
pub const SMALL_HEIGHT: f32 = 24.0;
pub const SMALL_RADIUS: f32 = 4.0;
pub const SMALL_PADDING: f32 = 12.0;
/// The glyph of a labelled icon button, and the gap between it and the label.
pub const ICON_SIZE: f32 = 16.0;
pub const ICON_GAP: f32 = 8.0;

/// Fill colour change on hover and press.
pub const HOVER: Motion = Motion::of(Kind::Hover);
/// Press scale.
pub const PRESS: Motion = Motion::of(Kind::Press);
/// Focus ring opacity.
pub const FOCUS: Motion = Motion::of(Kind::Focus);

/// Which button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    /// As [`ButtonKind::Secondary`], and the only kind that scales down when pressed
    /// ([`PRESS_SCALE`]).
    Ghost,
}

/// The ring at corner `radius`: the button ring at the theme's radius, else on the edge. The same
/// for every kind: focus-visible adds the outline and nothing else (R4).
fn ring(theme: &Theme, radius: f32) -> RingKind {
    if radius == theme.item_radius {
        RingKind::Button
    } else {
        RingKind::Edge { radius }
    }
}

/// What [`Ui::button_with`] is given besides its rect and text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonOptions<'a> {
    pub kind: ButtonKind,
    /// 24 high whatever the rect says (the top stays), radius 4, padding 0 12.
    pub small: bool,
    /// A glyph before the label: [`ICON_SIZE`] px, [`ICON_GAP`] from the label.
    pub icon: Option<&'a str>,
}

impl Default for ButtonOptions<'_> {
    fn default() -> Self {
        ButtonOptions {
            kind: ButtonKind::Secondary,
            small: false,
            icon: None,
        }
    }
}

/// A button that is only a glyph: ghost behaviour, the glyph centred in the caller's rect.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconButton<'a> {
    pub glyph: &'a str,
    pub glyph_size: f32,
    /// The glyph's colour; `None` is the ghost label colour (`fg_secondary`).
    pub color: Option<Rgba>,
    pub radius: f32,
    /// The accessible name.
    pub name: &'a str,
}

/// The badge's height, which is also its least width: a 15 px circle for an empty badge.
pub const BADGE_HEIGHT: f32 = 15.0;
/// The least width of a badge.
pub const BADGE_MIN_WIDTH: f32 = 15.0;
/// A badge's horizontal padding round its text.
pub const BADGE_PAD: f32 = 4.0;
/// How far a badge's top-right corner lies from the button's right edge and from its top.
pub const BADGE_INSET: (f32, f32) = (1.0, 4.0);

/// What [`Ui::icon_button_with`] is given besides the [`IconButton`]: a badge over its corner and
/// the open state. A struct of its own so [`IconButton`], which apps build by literal, gains no
/// field (R-infra-7); every later field stays additive.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[non_exhaustive]
pub struct IconButtonExtras<'a> {
    /// A badge at the button's top right: a pill in `Theme::attention` with this text in
    /// `Theme::on_attention`; `Some("")` is a plain 15 px circle; `None` draws no badge.
    pub badge: Option<&'a str>,
    /// The button's popover or panel is open: it rests on the ghost hover fill and its node is
    /// expanded.
    pub open: bool,
}

impl<'a> IconButtonExtras<'a> {
    /// No badge and not open: what [`Ui::icon_button`] draws.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The extras with a badge showing `text`.
    #[must_use]
    pub fn with_badge(mut self, text: &'a str) -> Self {
        self.badge = Some(text);
        self
    }

    /// The extras with the open state set or cleared.
    #[must_use]
    pub fn with_open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
}

/// What the pointer and keyboard are doing to a button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ButtonState {
    pub hovered: bool,
    pub pressed: bool,
    pub focus_visible: bool,
}

/// The continuous look of a button.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ButtonLook {
    pub fill: Rgba,
    pub label: Rgba,
    /// Scale about the rect's centre; 1.0 pushes no transform.
    pub scale: f32,
    /// Focus ring opacity; 0.0 draws no ring.
    pub ring: f32,
}

impl ButtonLook {
    /// The look `state` settles to. The look of the source's dialog buttons (R4, D269): a
    /// primary rests on `surface_input` with a `fg_primary` label, a secondary rests clear (in the
    /// hover colour, so the fade has no dark middle) with a `fg_secondary` label; both take
    /// `surface_hover` on hover and `surface_active` pressed, with no press scale. A ghost looks
    /// as a secondary and also scales by [`PRESS_SCALE`] when pressed.
    pub fn of(theme: &Theme, kind: ButtonKind, state: ButtonState) -> ButtonLook {
        let clear = {
            let [r, g, b, _] = theme.surface_hover;
            [r, g, b, 0]
        };
        let fill = match (kind, state.pressed, state.hovered) {
            (_, true, _) => theme.surface_active,
            (_, false, true) => theme.surface_hover,
            (ButtonKind::Primary, false, false) => theme.surface_input,
            (ButtonKind::Secondary | ButtonKind::Ghost, false, false) => clear,
        };
        ButtonLook {
            fill,
            label: match kind {
                ButtonKind::Primary => theme.fg_primary,
                ButtonKind::Secondary | ButtonKind::Ghost => theme.fg_secondary,
            },
            scale: if state.pressed && kind == ButtonKind::Ghost {
                PRESS_SCALE
            } else {
                1.0
            },
            ring: if state.focus_visible { 1.0 } else { 0.0 },
        }
    }
}

/// What a button shows in its rect.
#[derive(Clone, Copy)]
pub(super) enum Content<'a> {
    Label {
        text: &'a str,
        icon: Option<&'a str>,
    },
    Glyph {
        glyph: &'a str,
        size: f32,
    },
    /// The toolbar's glyph and elided text, drawn by `toolbar::paint_label`.
    Toolbar {
        glyph: &'a str,
        text: &'a str,
    },
}

/// Draws a button in `r` with `look`. `kind` is the look's own: [`ButtonLook::of`] already took it
/// into account, and the drawing is the same for every kind (R4).
pub fn paint<H: Copy + PartialEq>(
    p: &mut Painter<'_, H>,
    r: Rect,
    text: &str,
    _kind: ButtonKind,
    look: &ButtonLook,
) {
    let radius = p.theme.item_radius;
    paint_content(p, r, radius, Content::Label { text, icon: None }, look);
}

/// [`paint`] for [`Ui::button_with`]'s variants: `r` is cut to 24 high when `options.small`, the
/// corner radius, the glyph and the ghost fill follow `options`. For specimen sheets.
pub fn paint_with<H: Copy + PartialEq>(
    p: &mut Painter<'_, H>,
    r: Rect,
    text: &str,
    options: &ButtonOptions<'_>,
    look: &ButtonLook,
) {
    let (r, radius) = if options.small {
        (
            Rect {
                h: SMALL_HEIGHT,
                ..r
            },
            SMALL_RADIUS,
        )
    } else {
        (r, p.theme.item_radius)
    };
    let content = Content::Label {
        text,
        icon: options.icon,
    };
    paint_content(p, r, radius, content, look);
}

/// [`paint`] for [`Ui::icon_button`]: the ghost look of `button` over the caller's rect.
pub fn paint_icon<H: Copy + PartialEq>(
    p: &mut Painter<'_, H>,
    r: Rect,
    button: &IconButton<'_>,
    look: &ButtonLook,
) {
    let content = Content::Glyph {
        glyph: button.glyph,
        size: button.glyph_size,
    };
    let look = ButtonLook {
        label: button.color.unwrap_or(look.label),
        ..*look
    };
    paint_content(p, r, button.radius, content, &look);
}

/// The badge over `r`'s top right corner: a fully round pill in `attention()`, at least
/// [`BADGE_MIN_WIDTH`] wide, `text` in `on_attention()` centred in it.
fn paint_badge<H: Copy + PartialEq>(p: &mut Painter<'_, H>, r: Rect, text: &str) {
    let t = p.theme;
    let spec = Spec::plain(text, Style::ui(t.font_s, t.on_attention()).bold());
    let w = if text.is_empty() {
        BADGE_MIN_WIDTH
    } else {
        (p.measure(&spec).0 + 2.0 * BADGE_PAD).max(BADGE_MIN_WIDTH)
    };
    let pill = Rect::new(
        r.right() - BADGE_INSET.0 - w,
        r.y + BADGE_INSET.1,
        w,
        BADGE_HEIGHT,
    );
    p.fill(pill, BADGE_HEIGHT / 2.0, t.attention());
    if !text.is_empty() {
        p.text_centered(&spec, pill);
    }
}

pub(super) fn paint_content<H: Copy + PartialEq>(
    p: &mut Painter<'_, H>,
    r: Rect,
    radius: f32,
    content: Content<'_>,
    look: &ButtonLook,
) {
    let t = p.theme;
    let scaled = look.scale != 1.0;
    if scaled {
        p.push_xform(Xform {
            origin: (r.x + r.w / 2.0, r.y + r.h / 2.0),
            scale: look.scale,
            dx: 0.0,
            dy: 0.0,
            alpha: 1.0,
        });
    }
    // A button clear at rest has no fill to draw.
    if look.fill[3] > 0 {
        p.fill(r, radius, look.fill);
    }
    match content {
        Content::Label { text, icon: None } => {
            p.text_centered(&label(&t, text, look.label), r);
        }
        Content::Label {
            text,
            icon: Some(glyph),
        } => {
            let glyph = icon::glyph(glyph, ICON_SIZE, look.label);
            let text = label(&t, text, look.label);
            let (gw, tw) = (p.measure(&glyph).0, p.measure(&text).0);
            let x = r.x + (r.w - (gw + ICON_GAP + tw)) / 2.0;
            p.text_centered(&glyph, Rect::new(x, r.y, gw, r.h));
            p.text_centered(&text, Rect::new(x + gw + ICON_GAP, r.y, tw, r.h));
        }
        Content::Glyph { glyph, size } => {
            p.text_centered(&icon::glyph(glyph, size, look.label), r);
        }
        Content::Toolbar { glyph, text } => {
            super::toolbar::paint_label(p, r, glyph, text, look.label);
        }
    }
    focus_ring::paint(p, r, ring(&t, radius), look.ring);
    if scaled {
        p.pop_xform();
    }
}

/// Draws a primary or secondary button in `r` and registers `hit` over it. The Painter form: a
/// [`Ui`] has [`Ui::button`], which also handles focus, keys and the accessibility node.
pub fn button<H: Copy + PartialEq>(
    p: &mut Painter<'_, H>,
    r: Rect,
    text: &str,
    primary: bool,
    hit: H,
) {
    let kind = if primary {
        ButtonKind::Primary
    } else {
        ButtonKind::Secondary
    };
    let state = ButtonState {
        hovered: p.hovered(hit),
        ..ButtonState::default()
    };
    let look = ButtonLook::of(&p.theme, kind, state);
    paint(p, r, text, kind, &look);
    p.hit(r, hit);
}

/// The width [`button`] needs for `text`: the label and 16 px each side.
pub fn button_width<H: Copy + PartialEq>(p: &mut Painter<'_, H>, text: &str) -> f32 {
    let t = p.theme;
    p.measure(&label(&t, text, t.fg_primary)).0 + 32.0
}

/// The width [`Ui::button_with`] fits: the label, the glyph and its gap when there is one, and
/// the padding (16 each side, 12 for a small button).
pub fn button_width_with<H: Copy + PartialEq>(
    p: &mut Painter<'_, H>,
    text: &str,
    options: &ButtonOptions<'_>,
) -> f32 {
    let t = p.theme;
    let pad = if options.small { SMALL_PADDING } else { 16.0 };
    let glyph = match options.icon {
        Some(g) => p.measure(&icon::glyph(g, ICON_SIZE, t.fg_primary)).0 + ICON_GAP,
        None => 0.0,
    };
    p.measure(&label(&t, text, t.fg_primary)).0 + glyph + 2.0 * pad
}

impl Ui<'_> {
    /// A button under `key` in `rect`. `clicked` on a pointer click, Enter or Space while focused,
    /// or an accessibility default action. Disabled (see [`Ui::with_enabled`]) it reports nothing.
    pub fn button(&mut self, key: impl Hash, rect: Rect, text: &str, kind: ButtonKind) -> Response {
        let radius = self.theme().item_radius;
        let content = Content::Label { text, icon: None };
        self.button_inner(key, rect, radius, content, kind, text)
    }

    /// [`Ui::button`] with the options of [`ButtonOptions`]: a ghost, a small button (24 high,
    /// the top of `rect` kept) and a glyph before the label.
    pub fn button_with(
        &mut self,
        key: impl Hash,
        rect: Rect,
        text: &str,
        options: &ButtonOptions<'_>,
    ) -> Response {
        let (rect, radius) = if options.small {
            (
                Rect {
                    h: SMALL_HEIGHT,
                    ..rect
                },
                SMALL_RADIUS,
            )
        } else {
            (rect, self.theme().item_radius)
        };
        let content = Content::Label {
            text,
            icon: options.icon,
        };
        self.button_inner(key, rect, radius, content, options.kind, text)
    }

    /// A ghost button holding only a glyph, centred in `rect` (the caller's rect is its size: 28
    /// by 28, 24 by 24, ...). Role button named `button.name`; Enter and Space click.
    pub fn icon_button(&mut self, key: impl Hash, rect: Rect, button: &IconButton<'_>) -> Response {
        self.icon_button_with(key, rect, button, &IconButtonExtras::default())
    }

    /// [`Self::icon_button`] with the [`IconButtonExtras`]: a badge over the button's top right
    /// corner (drawn above the glyph and never clipped by the button; it takes no input of its
    /// own) and the open state (the ghost hover fill at rest, the node `Expanded`). The node's
    /// description is the badge's text when it has one. With the default extras it is exactly
    /// `icon_button`, and the same key gives the same ids and state.
    pub fn icon_button_with(
        &mut self,
        key: impl Hash,
        rect: Rect,
        button: &IconButton<'_>,
        extras: &IconButtonExtras<'_>,
    ) -> Response {
        self.icon_button_extras(key, rect, button, Sense::CLICK_FOCUS, extras)
    }

    /// [`Self::icon_button`] registered with `sense`, for a composite that decides which of its
    /// buttons is a tab stop.
    pub(crate) fn icon_button_sensed(
        &mut self,
        key: impl Hash,
        rect: Rect,
        button: &IconButton<'_>,
        sense: Sense,
    ) -> Response {
        self.icon_button_extras(key, rect, button, sense, &IconButtonExtras::default())
    }

    fn icon_button_extras(
        &mut self,
        key: impl Hash,
        rect: Rect,
        button: &IconButton<'_>,
        sense: Sense,
        extras: &IconButtonExtras<'_>,
    ) -> Response {
        let content = Content::Glyph {
            glyph: button.glyph,
            size: button.glyph_size,
        };
        self.button_inner_colored(
            key,
            rect,
            button.radius,
            content,
            ButtonKind::Ghost,
            button.name,
            (button.color, sense),
            extras,
        )
    }

    /// [`Ui::toolbar_label`]'s button: the ghost look at the theme's radius with `color` for the
    /// glyph and text, the toolbar's own glyph and elided text as the content.
    pub(super) fn toolbar_label_button(
        &mut self,
        key: impl Hash,
        rect: Rect,
        (glyph, text, name): (&str, &str, &str),
        color: Rgba,
    ) -> Response {
        let radius = self.theme().item_radius;
        self.button_inner_colored(
            key,
            rect,
            radius,
            Content::Toolbar { glyph, text },
            ButtonKind::Ghost,
            name,
            (Some(color), Sense::CLICK_FOCUS),
            &IconButtonExtras::default(),
        )
    }

    /// Consumes the activation `keys` of `id` and says whether one activates it. Enabled, the
    /// first key found is taken and the rest stay for later handlers. Disabled, every one is taken
    /// and nothing activates, so a key the widget would handle reaches no shortcut. A Control, Alt
    /// or Command chord on one of them is not the widget's: it stays a shortcut.
    pub(crate) fn activation_keys(
        &mut self,
        id: WidgetId,
        enabled: bool,
        keys: &[NamedKey],
    ) -> bool {
        if enabled {
            return keys.iter().any(|k| self.consume_plain_key(id, *k));
        }
        for k in keys {
            while self.consume_plain_key(id, *k) {}
        }
        false
    }

    fn button_inner(
        &mut self,
        key: impl Hash,
        rect: Rect,
        radius: f32,
        content: Content<'_>,
        kind: ButtonKind,
        name: &str,
    ) -> Response {
        self.button_inner_colored(
            key,
            rect,
            radius,
            content,
            kind,
            name,
            (None, Sense::CLICK_FOCUS),
            &IconButtonExtras::default(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn button_inner_colored(
        &mut self,
        key: impl Hash,
        rect: Rect,
        radius: f32,
        content: Content<'_>,
        kind: ButtonKind,
        name: &str,
        (color, sense): (Option<Rgba>, Sense),
        extras: &IconButtonExtras<'_>,
    ) -> Response {
        let id = self.id(key);
        let mut r = self.interact(id, rect, sense);
        if self.activation_keys(id, r.enabled, &[NamedKey::Enter, NamedKey::Space]) {
            r.clicked = true;
        }

        let state = ButtonState {
            hovered: r.hovered,
            pressed: r.pressed,
            focus_visible: r.focus_visible,
        };
        let mut target = ButtonLook::of(self.theme(), kind, state);
        if extras.open && !state.hovered && !state.pressed {
            // Open: at rest the ghost's hover fill.
            target.fill = self.theme().surface_hover;
        }
        let look = ButtonLook {
            fill: self.animate_color(id.with("fill"), target.fill, &HOVER),
            label: color.unwrap_or(target.label),
            scale: self.animate_f32(id.with("press"), target.scale, &PRESS),
            ring: self.animate_f32(id.with("ring"), target.ring, &FOCUS),
        };
        paint_content(self.painter(), rect, radius, content, &look);
        if let Some(text) = extras.badge {
            paint_badge(self.painter(), rect, text);
        }

        let mut node = Node::new(id, Role::Button, name, rect);
        node.description = extras.badge.filter(|b| !b.is_empty()).map(str::to_owned);
        if extras.open {
            node.states.insert(State::Expanded);
        }
        if r.enabled {
            if sense.focusable {
                node.states.insert(State::Focusable);
            }
            node.actions.insert(Action::Default);
        } else {
            node.states.insert(State::Disabled);
        }
        self.node(node);
        r
    }
}
