//! The split button (`widget.split-button` acceptance): the hidden arrow is the plain button, the
//! two parts' layout, events and keys, the focus order, the joined and separate looks, the label's
//! elision, the nodes, a disabled scope and touch.

use lune_ui_core::access::{AccessAction, Action, Role, State};
use lune_ui_core::color::premul;
use lune_ui_core::icon;
use lune_ui_core::input::{FrameOutput, Key, Modifiers, NamedKey, PointerButton};
use lune_ui_core::paint::{Painter, Rect};
use lune_ui_core::scene::Scene;
use lune_ui_core::shortcuts::{Binding, Chord, Mods, Scope};
use lune_ui_core::testing::{FakeText, UiHarness, disabled_violations};
use lune_ui_core::text::{Spec, TextKey, elide};
use lune_ui_core::theme::DARK;
use lune_ui_core::ui::{Ui, WidgetId};
use lune_ui_core::widgets::button::{
    ButtonKind, ButtonOptions, ICON_GAP, ICON_SIZE, IconButton, button_width_with,
};
use lune_ui_core::widgets::label::label;
use lune_ui_core::widgets::menu::MenuPlace;
use lune_ui_core::widgets::popover::{PlaceAlign, Side};
use lune_ui_core::widgets::split_button::{
    ARROW_GLYPH, ARROW_WIDTH, SplitButton, SplitButtonResponse, menu_place, width,
};

const WIN: (f32, f32) = (400.0, 200.0);
const R: Rect = Rect::new(20.0, 20.0, 120.0, 32.0);
const P: PointerButton = PointerButton::Primary;

fn id() -> WidgetId {
    WidgetId::ROOT.with("s")
}

fn arrow_id() -> WidgetId {
    id().with("arrow")
}

/// A labelled joined button with its arrow.
fn joined() -> SplitButton<'static> {
    SplitButton::labelled("Open").with_menu("Choose")
}

fn show(
    h: &mut UiHarness,
    ms: u64,
    rect: Rect,
    b: &SplitButton<'_>,
) -> (Scene, SplitButtonResponse, FrameOutput) {
    let mut resp = None;
    let (scene, out) = h
        .at_ms(ms)
        .frame(|ui| resp = Some(ui.split_button("s", rect, b)));
    (scene, resp.expect("the frame ran"), out)
}

fn key(h: &mut UiHarness, k: NamedKey) {
    h.input.key_down(Key::Named(k), None);
}

fn with_modifiers(h: &mut UiHarness, m: Modifiers, k: NamedKey) {
    h.input.set_modifiers(m);
    key(h, k);
    h.input.set_modifiers(Modifiers::default());
}

fn alt() -> Modifiers {
    Modifiers {
        alt: true,
        ..Modifiers::default()
    }
}

fn centre(r: Rect) -> (f32, f32) {
    (r.x + r.w / 2.0, r.y + r.h / 2.0)
}

/// The fills of the scene: (rect, radii, colour).
fn fills(scene: &Scene) -> Vec<([f32; 4], [f32; 4], [f32; 4])> {
    scene.layers[0]
        .geometry
        .under
        .iter()
        .map(|s| (s.rect, s.radii, s.color))
        .collect()
}

fn rect4(r: Rect) -> [f32; 4] {
    [r.x, r.y, r.w, r.h]
}

fn key_of(spec: &Spec) -> TextKey {
    TextKey(spec.cache_key(1.0))
}

fn text_keys(scene: &Scene) -> Vec<TextKey> {
    scene.layers[0].texts.iter().map(|t| t.key).collect()
}

/// A harness that has shown `b` and is settled on it.
fn settled(rect: Rect, b: &SplitButton<'_>) -> UiHarness {
    let mut h = UiHarness::new(WIN);
    show(&mut h, 0, rect, b);
    h
}

// The hidden arrow is the plain button.

/// `old` and `new` record the same scene and the same nodes through rest, hover, press, release
/// and focus-visible.
fn same_over_states(rect: Rect, old: impl Fn(&mut Ui<'_>), new: impl Fn(&mut Ui<'_>)) {
    let (mut a, mut b) = (UiHarness::new(WIN), UiHarness::new(WIN));
    let step = |a: &mut UiHarness, b: &mut UiHarness, ms: u64, what: &str| {
        let (sa, oa) = a.at_ms(ms).frame(&old);
        let (sb, ob) = b.at_ms(ms).frame(&new);
        assert_eq!(sa, sb, "{what}: scene");
        assert_eq!(oa.tree, ob.tree, "{what}: nodes");
    };
    step(&mut a, &mut b, 0, "rest");
    let (x, y) = centre(rect);
    a.input.pointer_to(x, y);
    b.input.pointer_to(x, y);
    step(&mut a, &mut b, 10, "hover starts");
    step(&mut a, &mut b, 300, "hovered");
    a.input.press(P);
    b.input.press(P);
    step(&mut a, &mut b, 310, "pressed");
    step(&mut a, &mut b, 400, "held");
    a.input.release(P);
    b.input.release(P);
    step(&mut a, &mut b, 410, "released");
    a.input.pointer_leave();
    b.input.pointer_leave();
    key(&mut a, NamedKey::Tab);
    key(&mut b, NamedKey::Tab);
    step(&mut a, &mut b, 500, "focus-visible");
    step(&mut a, &mut b, 900, "focus settled");
}

#[test]
fn an_icon_part_with_the_arrow_hidden_is_icon_button() {
    let rect = Rect::new(20.0, 20.0, 28.0, 28.0);
    for color in [None, Some(DARK.fg_muted)] {
        let plain = IconButton {
            glyph: icon::ADD,
            glyph_size: ICON_SIZE,
            color,
            radius: DARK.item_radius,
            name: "New",
        };
        let b = SplitButton::icon(icon::ADD, "New");
        let b = color.map_or(b, |c| b.with_color(c));
        same_over_states(
            rect,
            |ui| {
                ui.icon_button("s", rect, &plain);
            },
            |ui| {
                let r = ui.split_button("s", rect, &b);
                assert_eq!((r.menu, r.arrow, r.arrow_rect), (None, None, None));
            },
        );
    }
}

#[test]
fn a_labelled_part_with_the_arrow_hidden_is_button_with() {
    for kind in [
        ButtonKind::Ghost,
        ButtonKind::Primary,
        ButtonKind::Secondary,
    ] {
        for glyph in [None, Some(icon::ADD)] {
            let options = ButtonOptions {
                kind,
                small: false,
                icon: glyph,
            };
            let b = SplitButton::labelled("Commit").with_kind(kind);
            let b = glyph.map_or(b, |g| b.with_glyph(g));
            same_over_states(
                R,
                |ui| {
                    ui.button_with("s", R, "Commit", &options);
                },
                |ui| {
                    ui.split_button("s", R, &b);
                },
            );
        }
    }
}

// Layout.

#[test]
fn the_arrow_is_the_right_part_and_the_main_part_the_rest_less_the_gap() {
    let mut h = UiHarness::new(WIN);
    let (_, r, _) = show(&mut h, 0, R, &joined());
    assert_eq!(
        r.arrow_rect,
        Some(Rect::new(R.right() - ARROW_WIDTH, R.y, ARROW_WIDTH, R.h))
    );
    assert_eq!(r.main_rect, Rect::new(R.x, R.y, R.w - ARROW_WIDTH, R.h));
    let b = SplitButton::labelled("Commit")
        .with_menu("Options")
        .with_kind(ButtonKind::Primary)
        .with_gap(4.0)
        .with_arrow_width(32.0);
    let (_, r, _) = show(&mut h, 10, R, &b);
    assert_eq!(
        r.arrow_rect,
        Some(Rect::new(R.right() - 32.0, R.y, 32.0, R.h))
    );
    assert_eq!(r.main_rect, Rect::new(R.x, R.y, R.w - 32.0 - 4.0, R.h));
    let (_, r, _) = show(&mut h, 20, R, &SplitButton::labelled("Open"));
    assert_eq!((r.main_rect, r.arrow_rect), (R, None));
}

#[test]
fn width_is_the_main_part_plus_the_gap_and_the_arrow() {
    let mut text = FakeText;
    let mut p = Painter::<u8>::new(
        1.0,
        Rect::new(0.0, 0.0, 400.0, 200.0),
        &mut text,
        None,
        DARK,
    );
    let icon_only = SplitButton::icon(icon::ADD, "New");
    assert_eq!(width(&mut p, &icon_only, 28.0), 28.0);
    assert_eq!(
        width(&mut p, &icon_only.with_menu("m"), 28.0),
        28.0 + ARROW_WIDTH
    );
    let labelled = SplitButton::labelled("Commit")
        .with_kind(ButtonKind::Primary)
        .with_glyph(icon::ADD);
    let options = ButtonOptions {
        kind: ButtonKind::Primary,
        small: false,
        icon: Some(icon::ADD),
    };
    let main = button_width_with(&mut p, "Commit", &options);
    assert_eq!(width(&mut p, &labelled, 32.0), main);
    let split = labelled.with_menu("o").with_gap(4.0).with_arrow_width(32.0);
    assert_eq!(width(&mut p, &split, 32.0), main + 4.0 + 32.0);
}

#[test]
fn menu_place_is_below_or_above_the_arrow_aligned_to_its_right_edge() {
    let anchor = Rect::new(10.0, 20.0, 16.0, 28.0);
    for (up, side) in [(false, Side::Bottom), (true, Side::Top)] {
        assert_eq!(
            menu_place(anchor, up),
            MenuPlace::Anchor {
                rect: anchor,
                side,
                align: PlaceAlign::End,
                gap: 4.0
            }
        );
    }
}

#[test]
fn the_chevron_up_is_codicon_eab7() {
    assert_eq!(icon::CHEVRON_UP, "\u{eab7}");
}

// Events.

#[test]
fn a_click_on_each_part_reports_that_part_only() {
    let mut h = settled(R, &joined());
    let main = Rect::new(R.x, R.y, R.w - ARROW_WIDTH, R.h);
    let (x, y) = centre(main);
    h.input.pointer_to(x, y).click(P);
    let (_, r, _) = show(&mut h, 10, R, &joined());
    assert!(r.main_clicked && r.menu.is_none());
    let (x, y) = centre(r.arrow_rect.expect("the arrow"));
    h.input.pointer_to(x, y).click(P);
    let (_, r, _) = show(&mut h, 20, R, &joined());
    assert!(!r.main_clicked);
    assert_eq!(r.menu, r.arrow_rect);
}

#[test]
fn enter_and_space_activate_the_focused_part() {
    for k in [NamedKey::Enter, NamedKey::Space] {
        let mut h = settled(R, &joined());
        key(&mut h, NamedKey::Tab);
        let (_, r, out) = show(&mut h, 10, R, &joined());
        assert_eq!(out.focused, Some(id()));
        key(&mut h, k);
        let (_, r2, _) = show(&mut h, 20, R, &joined());
        assert!(
            r2.main_clicked && r2.menu.is_none(),
            "{k:?} on the main part"
        );
        assert!(r2.main.clicked, "{k:?}: main.clicked is the activation too");
        assert!(!r.main_clicked);
        key(&mut h, NamedKey::Tab);
        let (_, _, out) = show(&mut h, 30, R, &joined());
        assert_eq!(out.focused, Some(arrow_id()));
        key(&mut h, k);
        let (_, r3, _) = show(&mut h, 40, R, &joined());
        assert!(!r3.main_clicked, "{k:?} on the arrow");
        assert!(!r3.main.clicked);
        assert!(r3.arrow.as_ref().is_some_and(|a| a.clicked));
        assert_eq!(r3.menu, r3.arrow_rect);
        let (_, r4, _) = show(&mut h, 50, R, &joined());
        assert_eq!(r4.menu, None, "once per press");
    }
}

#[test]
fn the_default_action_activates_the_part_it_names() {
    let mut h = settled(R, &joined());
    h.input.access(AccessAction {
        target: id(),
        action: Action::Default,
        value: None,
    });
    let (_, r, _) = show(&mut h, 10, R, &joined());
    assert!(r.main_clicked && r.menu.is_none());
    h.input.access(AccessAction {
        target: arrow_id(),
        action: Action::Default,
        value: None,
    });
    let (_, r, _) = show(&mut h, 20, R, &joined());
    assert!(!r.main_clicked);
    assert_eq!(r.menu, r.arrow_rect);
}

fn bind_alt_down(h: &mut UiHarness) {
    let chord = Chord {
        mods: Mods {
            alt: true,
            ..Mods::default()
        },
        ..Chord::key(Key::Named(NamedKey::ArrowDown))
    };
    h.shortcuts.add(Binding::new(Scope::Global, chord, "go"));
}

#[test]
fn alt_down_with_either_part_focused_asks_for_the_menu_and_is_taken() {
    for tabs in [1, 2] {
        let mut h = settled(R, &joined());
        bind_alt_down(&mut h);
        for i in 0..tabs {
            key(&mut h, NamedKey::Tab);
            show(&mut h, 10 + i, R, &joined());
        }
        with_modifiers(&mut h, alt(), NamedKey::ArrowDown);
        let (_, r, out) = show(&mut h, 100, R, &joined());
        assert_eq!(r.menu, r.arrow_rect, "{tabs} tabs");
        assert!(!r.main_clicked);
        assert!(out.fired.is_empty(), "the key is consumed");
    }
}

#[test]
fn control_alt_down_and_a_plain_down_are_not_taken() {
    let mut h = settled(R, &joined());
    let chord = Chord {
        mods: Mods {
            alt: true,
            ctrl: true,
            ..Mods::default()
        },
        ..Chord::key(Key::Named(NamedKey::ArrowDown))
    };
    h.shortcuts.add(Binding::new(Scope::Global, chord, "go"));
    key(&mut h, NamedKey::Tab);
    show(&mut h, 10, R, &joined());
    let m = Modifiers {
        alt: true,
        control: true,
        ..Modifiers::default()
    };
    with_modifiers(&mut h, m, NamedKey::ArrowDown);
    let (_, r, out) = show(&mut h, 20, R, &joined());
    assert_eq!(r.menu, None);
    assert_eq!(out.fired.len(), 1, "it stays a shortcut");
    key(&mut h, NamedKey::ArrowDown);
    let (_, r, _) = show(&mut h, 30, R, &joined());
    assert_eq!(r.menu, None);
}

#[test]
fn with_the_arrow_hidden_alt_down_is_left_to_the_apps_shortcuts() {
    let b = SplitButton::labelled("Open");
    let mut h = settled(R, &b);
    bind_alt_down(&mut h);
    key(&mut h, NamedKey::Tab);
    show(&mut h, 10, R, &b);
    with_modifiers(&mut h, alt(), NamedKey::ArrowDown);
    let (_, r, out) = show(&mut h, 20, R, &b);
    assert_eq!(r.menu, None);
    assert_eq!(out.fired.len(), 1);
}

#[test]
fn a_disabled_main_part_reports_nothing_and_the_arrow_still_works() {
    let b = joined().with_main_enabled(false);
    let mut h = settled(R, &b);
    let (x, y) = centre(Rect::new(R.x, R.y, R.w - ARROW_WIDTH, R.h));
    h.input.pointer_to(x, y).click(P);
    let (_, r, out) = show(&mut h, 10, R, &b);
    assert!(!r.main_clicked && !r.main.clicked);
    let node = out.tree.get(id()).expect("the main node");
    assert!(node.states.contains(State::Disabled));
    assert!(!node.states.contains(State::Focusable));
    let (x, y) = centre(r.arrow_rect.expect("the arrow"));
    h.input.pointer_to(x, y).click(P);
    let (_, r, _) = show(&mut h, 20, R, &b);
    assert_eq!(r.menu, r.arrow_rect);
    // Tab skips the disabled part.
    let mut h = settled(R, &b);
    key(&mut h, NamedKey::Tab);
    let (_, _, out) = show(&mut h, 10, R, &b);
    assert_eq!(out.focused, Some(arrow_id()));
}

#[test]
fn a_disabled_scope_takes_the_keys_reports_nothing_and_marks_both_nodes() {
    let b = joined();
    let mut h = settled(R, &b);
    for k in [NamedKey::Enter, NamedKey::Space, NamedKey::ArrowDown] {
        h.shortcuts
            .add(Binding::new(Scope::Global, Chord::key(Key::Named(k)), "go"));
    }
    bind_alt_down(&mut h);
    // Focus the arrow while enabled, then disable the scope.
    key(&mut h, NamedKey::Tab);
    show(&mut h, 10, R, &b);
    key(&mut h, NamedKey::Tab);
    show(&mut h, 20, R, &b);
    let frame = |h: &mut UiHarness, ms: u64| {
        let mut r = None;
        let (_, out) = h.at_ms(ms).frame(|ui| {
            r = Some(ui.with_enabled(false, |ui| ui.split_button("s", R, &b)));
        });
        (r.expect("the frame ran"), out)
    };
    frame(&mut h, 30);
    for (i, (k, m)) in [
        (NamedKey::Enter, Modifiers::default()),
        (NamedKey::Space, Modifiers::default()),
        (NamedKey::ArrowDown, alt()),
    ]
    .into_iter()
    .enumerate()
    {
        with_modifiers(&mut h, m, k);
        let (r, out) = frame(&mut h, 40 + i as u64 * 10);
        assert!(out.fired.is_empty(), "{k:?}");
        assert!(!r.main_clicked && r.menu.is_none(), "{k:?}");
    }
    let (_, out) = frame(&mut h, 100);
    assert_eq!(disabled_violations(&out.tree, id()), []);
    assert_eq!(disabled_violations(&out.tree, arrow_id()), []);
    assert!(out.tree.get(arrow_id()).is_some());
}

// Focus and nodes.

#[test]
fn tab_reaches_the_main_part_then_the_arrow_and_shift_tab_goes_back() {
    let mut h = settled(R, &joined());
    key(&mut h, NamedKey::Tab);
    assert_eq!(show(&mut h, 10, R, &joined()).2.focused, Some(id()));
    key(&mut h, NamedKey::Tab);
    assert_eq!(show(&mut h, 20, R, &joined()).2.focused, Some(arrow_id()));
    let shift = Modifiers {
        shift: true,
        ..Modifiers::default()
    };
    with_modifiers(&mut h, shift, NamedKey::Tab);
    assert_eq!(show(&mut h, 30, R, &joined()).2.focused, Some(id()));
}

#[test]
fn there_are_two_named_button_nodes_and_the_arrow_is_expanded_exactly_when_open() {
    let mut h = UiHarness::new(WIN);
    for open in [false, true] {
        let (_, _, out) = show(&mut h, 0, R, &joined().with_open(open));
        let main = out.tree.get(id()).expect("main");
        let arrow = out.tree.get(arrow_id()).expect("arrow");
        assert_eq!((main.role, arrow.role), (Role::Button, Role::Button));
        assert_eq!(
            (main.name.as_str(), arrow.name.as_str()),
            ("Open", "Choose")
        );
        assert!(main.states.contains(State::Focusable) && arrow.states.contains(State::Focusable));
        assert!(!main.states.contains(State::Expanded));
        assert_eq!(arrow.states.contains(State::Expanded), open);
    }
    let b = SplitButton::icon(icon::ADD, "New tab").with_menu("New tab menu");
    let (_, _, out) = show(&mut h, 10, R, &b);
    assert_eq!(out.tree.get(id()).expect("main").name, "New tab");
    assert_eq!(
        out.tree.get(arrow_id()).expect("arrow").name,
        "New tab menu"
    );
}

// The looks.

fn settle(h: &mut UiHarness, rect: Rect, b: &SplitButton<'_>) -> Scene {
    show(h, 5000, rect, b).0
}

#[test]
fn joined_ghost_at_rest_records_no_fill() {
    let mut h = settled(R, &joined());
    assert!(fills(&settle(&mut h, R, &joined())).is_empty());
}

#[test]
fn a_hovered_part_takes_a_second_level_on_the_kind_fill_of_the_whole() {
    let r = DARK.item_radius;
    let hover = premul(DARK.surface_hover);
    let (_, arrow) = {
        let mut h = settled(R, &joined());
        let (_, resp, _) = show(&mut h, 1, R, &joined());
        (resp.main_rect, resp.arrow_rect.expect("the arrow"))
    };
    let main = Rect::new(R.x, R.y, R.w - ARROW_WIDTH, R.h);

    let mut h = settled(R, &joined());
    let (x, y) = centre(main);
    h.input.pointer_to(x, y);
    show(&mut h, 10, R, &joined());
    let f = fills(&settle(&mut h, R, &joined()));
    assert!(f.contains(&(rect4(R), [r; 4], hover)), "the whole: {f:?}");
    assert!(
        f.contains(&(rect4(main), [r, 0.0, 0.0, r], hover)),
        "main: {f:?}"
    );
    assert!(
        f.iter().all(|s| s.0 != rect4(arrow)),
        "nothing on the arrow: {f:?}"
    );

    let mut h = settled(R, &joined());
    let (x, y) = centre(arrow);
    h.input.pointer_to(x, y);
    show(&mut h, 10, R, &joined());
    let f = fills(&settle(&mut h, R, &joined()));
    assert!(f.contains(&(rect4(R), [r; 4], hover)), "the whole: {f:?}");
    assert!(
        f.contains(&(rect4(arrow), [0.0, r, r, 0.0], hover)),
        "arrow: {f:?}"
    );
    assert!(
        f.iter().all(|s| s.0 != rect4(main)),
        "nothing on main: {f:?}"
    );
}

#[test]
fn open_with_the_pointer_away_fills_the_whole_and_the_arrow() {
    let r = DARK.item_radius;
    let hover = premul(DARK.surface_hover);
    let b = joined().with_open(true);
    let mut h = settled(R, &b);
    let f = fills(&settle(&mut h, R, &b));
    let arrow = Rect::new(R.right() - ARROW_WIDTH, R.y, ARROW_WIDTH, R.h);
    assert_eq!(f.len(), 2, "{f:?}");
    assert!(f.contains(&(rect4(R), [r; 4], hover)));
    assert!(f.contains(&(rect4(arrow), [0.0, r, r, 0.0], hover)));
}

#[test]
fn a_pressed_part_records_the_active_fill() {
    let main = Rect::new(R.x, R.y, R.w - ARROW_WIDTH, R.h);
    let arrow = Rect::new(R.right() - ARROW_WIDTH, R.y, ARROW_WIDTH, R.h);
    for (part, radii) in [
        (main, [DARK.item_radius, 0.0, 0.0, DARK.item_radius]),
        (arrow, [0.0, DARK.item_radius, DARK.item_radius, 0.0]),
    ] {
        let mut h = settled(R, &joined());
        let (x, y) = centre(part);
        h.input.pointer_to(x, y);
        show(&mut h, 10, R, &joined());
        h.input.press(P);
        show(&mut h, 20, R, &joined());
        let f = fills(&settle(&mut h, R, &joined()));
        assert!(
            f.contains(&(rect4(part), radii, premul(DARK.surface_active))),
            "{f:?}"
        );
        // No press scale while the arrow is shown.
        let scene = settle(&mut h, R, &joined());
        assert!(scene.layers[0].texts.iter().all(|t| t.scale == 1.0));
    }
}

#[test]
fn no_fill_is_narrower_than_two_pixels() {
    let main = Rect::new(R.x, R.y, R.w - ARROW_WIDTH, R.h);
    for b in [
        joined(),
        joined().with_open(true),
        joined().with_kind(ButtonKind::Primary),
    ] {
        let mut h = settled(R, &b);
        let (x, y) = centre(main);
        h.input.pointer_to(x, y);
        show(&mut h, 10, R, &b);
        for s in fills(&settle(&mut h, R, &b)) {
            assert!(s.0[2] >= 2.0 && s.0[3] >= 2.0, "{s:?}");
        }
    }
}

#[test]
fn the_separate_look_is_two_buttons_of_the_kind_with_nothing_over_the_gap() {
    let r = DARK.item_radius;
    let b = SplitButton::labelled("Commit")
        .with_menu("Options")
        .with_kind(ButtonKind::Primary)
        .with_gap(4.0)
        .with_arrow_width(32.0);
    let mut h = settled(R, &b);
    let f = fills(&settle(&mut h, R, &b));
    let main = Rect::new(R.x, R.y, R.w - 36.0, R.h);
    let arrow = Rect::new(R.right() - 32.0, R.y, 32.0, R.h);
    let want = premul(DARK.surface_input);
    assert_eq!(f.len(), 2, "{f:?}");
    assert!(f.contains(&(rect4(main), [r; 4], want)));
    assert!(f.contains(&(rect4(arrow), [r; 4], want)));
    let gap = (main.right(), arrow.x);
    assert!(
        f.iter()
            .all(|s| s.0[0] + s.0[2] <= gap.0 || s.0[0] >= gap.1)
    );
    // Open, the arrow rests on the hover fill.
    let b = b.with_open(true);
    show(&mut h, 6000, R, &b);
    let f = fills(&show(&mut h, 9000, R, &b).0);
    assert!(
        f.contains(&(rect4(arrow), [r; 4], premul(DARK.surface_hover))),
        "{f:?}"
    );
    assert!(f.contains(&(rect4(main), [r; 4], want)), "{f:?}");
}

#[test]
fn the_chevron_points_down_or_up_at_the_arrow_glyph_size() {
    for (up, glyph) in [(false, icon::CHEVRON_DOWN), (true, icon::CHEVRON_UP)] {
        for size in [ARROW_GLYPH, 10.0] {
            let b = joined().with_opens_up(up).with_arrow_glyph(size);
            let mut h = settled(R, &b);
            let keys = text_keys(&settle(&mut h, R, &b));
            let want = key_of(&icon::glyph(glyph, size, DARK.fg_secondary));
            assert!(keys.contains(&want), "up {up}, {size}");
            let other = if up {
                icon::CHEVRON_DOWN
            } else {
                icon::CHEVRON_UP
            };
            assert!(!keys.contains(&key_of(&icon::glyph(other, size, DARK.fg_secondary))));
        }
    }
}

// The label's elision.

#[test]
fn a_label_wider_than_its_part_is_cut_with_an_ellipsis_inside_the_part() {
    let text = "A rather long label for the footer";
    let ink = DARK.fg_muted;
    for glyph in [None, Some(icon::ADD)] {
        let b = SplitButton::labelled(text)
            .with_menu("Options")
            .with_color(ink)
            .with_opens_up(true);
        let b = glyph.map_or(b, |g| b.with_glyph(g));
        let mut probe = FakeText;
        let mut p = Painter::<u8>::new(
            1.0,
            Rect::new(0.0, 0.0, 400.0, 200.0),
            &mut probe,
            None,
            DARK,
        );
        let need = width(&mut p, &b, 32.0);
        let rect = Rect::new(20.0, 20.0, need * 0.6, 32.0);
        let mut h = settled(rect, &b);
        let (scene, resp, _) = show(&mut h, 5000, rect, &b);
        let glyph_w = glyph.map_or(0.0, |g| {
            p.measure(&icon::glyph(g, ICON_SIZE, ink)).0 + ICON_GAP
        });
        let room = resp.main_rect.w - 32.0 - glyph_w;
        let full = label(&DARK, text, ink);
        let cut = elide(&mut FakeText, &full, 1.0, room);
        assert_ne!(cut, full, "the label does not fit");
        let keys = text_keys(&scene);
        assert!(keys.contains(&key_of(&cut)), "the cut label is drawn");
        assert!(!keys.contains(&key_of(&full)), "the full label is not");
        let items = &scene.layers[0].texts;
        let drawn = items
            .iter()
            .find(|t| t.key == key_of(&cut))
            .expect("the label");
        assert!(drawn.x >= resp.main_rect.x);
        assert!(drawn.x + p.measure(&cut).0 <= resp.main_rect.right());
        if let Some(g) = glyph {
            let gk = key_of(&icon::glyph(g, ICON_SIZE, ink));
            let glyph_item = items.iter().find(|t| t.key == gk).expect("the glyph");
            assert!(glyph_item.x >= resp.main_rect.x);
        }
        // The chevron is the arrow's, up.
        assert!(keys.contains(&key_of(&icon::glyph(icon::CHEVRON_UP, ARROW_GLYPH, ink))));
    }
}

#[test]
fn a_label_that_fits_is_not_cut() {
    let b = joined();
    let mut h = settled(R, &b);
    let keys = text_keys(&settle(&mut h, R, &b));
    assert!(keys.contains(&key_of(&label(&DARK, "Open", DARK.fg_secondary))));
}

#[test]
fn a_rect_of_exactly_the_width_needed_cuts_nothing() {
    let mut probe = FakeText;
    let mut p = Painter::<u8>::new(
        1.0,
        Rect::new(0.0, 0.0, 400.0, 200.0),
        &mut probe,
        None,
        DARK,
    );
    for glyph in [None, Some(icon::ADD)] {
        let b = SplitButton::labelled("Open the profile list").with_menu("Options");
        let b = glyph.map_or(b, |g| b.with_glyph(g));
        let rect = Rect::new(20.0, 20.0, width(&mut p, &b, 32.0), 32.0);
        let mut h = settled(rect, &b);
        let keys = text_keys(&show(&mut h, 5000, rect, &b).0);
        let full = label(&DARK, "Open the profile list", DARK.fg_secondary);
        assert!(keys.contains(&key_of(&full)), "{glyph:?}");
    }
}

// Touch.

#[test]
fn a_touch_tap_at_each_parts_centre_activates_that_part_only() {
    let rect = Rect::new(100.0, 100.0, 44.0, 28.0);
    let b = SplitButton::icon(icon::ADD, "New").with_menu("Menu");
    let (main, arrow) = {
        let mut h = settled(rect, &b);
        let (_, r, _) = show(&mut h, 1, rect, &b);
        (r.main_rect, r.arrow_rect.expect("the arrow"))
    };
    let mut h = settled(rect, &b);
    let (x, y) = centre(main);
    h.input.touch_start(1, x, y);
    show(&mut h, 10, rect, &b);
    h.input.touch_end(1, x, y);
    let (_, r, _) = show(&mut h, 20, rect, &b);
    assert!(r.main_clicked && r.menu.is_none(), "the main centre: {r:?}");
    let (x, y) = centre(arrow);
    h.input.touch_start(2, x, y);
    show(&mut h, 30, rect, &b);
    h.input.touch_end(2, x, y);
    let (_, r, _) = show(&mut h, 40, rect, &b);
    assert!(!r.main_clicked, "the arrow centre: {r:?}");
    assert_eq!(r.menu, Some(arrow), "the arrow centre: {r:?}");
}
