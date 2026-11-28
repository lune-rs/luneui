---
id: widget.split-button
title: Split button
area: widget
status: done
consumers: luneterm
source: crates/lune-ui-core/src/widgets/split_button.rs, crates/lune-ui-core/tests/widget_split_button.rs, apps/gallery/src/pages/split_button.rs
owner: —
summary: Split button: a main part and an arrow part that asks for a menu; joined or separate look; two tab stops; the arrow can be hidden
---

## What it is

`Ui::split_button` over `SplitButton`: a main part (a glyph, a label or both) and, when `menu` is set, a small arrow part at its right edge. The main part's click is `main_clicked`; the arrow's click, Enter or Space on it, and Alt+Down on either part ask for a menu through `SplitButtonResponse::menu`, the arrow's rect. The widget never opens the menu (D292): the app opens it with `Ui::menu_lines` at `split_button::menu_place` [D448]. Two looks come from one struct: joined (`gap` 0: borderless, the whole shape takes the hover fill and the part under the pointer a second level) and separate segments (`gap` above 0: two buttons of the kind, as Lunegit's commit button). With the arrow hidden it is exactly `Ui::icon_button` or `Ui::button_with`.

## Needs

- A button that offers a menu beside its primary action, for a profile picker's "+" and a commit button's options (R-widget-2).
- Keyboard reach of both parts and an accessible name for each (R-widget-3, R-infra-4).

## Existing code

`crates/lune-ui-core/src/widgets/split_button.rs`: `SplitButton`, `SplitButtonResponse`, `Ui::split_button`, `menu_place`, `width`. It draws through `button.rs`'s `paint_content` and, with the arrow hidden, `Ui::button_inner_colored`. Tests: `crates/lune-ui-core/tests/widget_split_button.rs`, `tests/c4.rs`.

## Spec

### Evidence

Pinned: Lunegit f43cd4ae, Wane 69931d6, this repo da848a1. Read: this repo `crates/lune-ui-core/src/widgets/button.rs:167-210,292-340,506-596`, `crates/lune-ui-core/src/widgets/menu.rs` (the key loop); Lunegit `src/Lunegit.Desktop/App.axaml:485-528`, `src/Lunegit.Desktop/Views/SidePanels/CommitPanelView.axaml:351-372`; Luneterm 736c4fde `crates/luneterm/src/pane.rs:1579-1619` (the footer's New Tab button) and the consumer's request (profile picker, 2026-11-28).
Two shapes. The joined, borderless one is Luneterm's: the "+" of the tab strip and the footer's New Tab button, which get an arrow. The separate one is Lunegit's commit button: two surfaces, `SurfaceInput` at rest, `SurfaceHover` hover, `SurfaceActive` pressed, border 0, a 4 px gap, a 32 px chevron part with a 12 px chevron [L src/Lunegit.Desktop/App.axaml:485-528], [L src/Lunegit.Desktop/Views/SidePanels/CommitPanelView.axaml:351-372].
Conflicts (winner):
- Luneterm's footer button uses 4 and 8 px padding, a 6 px gap and a left-aligned label [LT crates/luneterm/src/pane.rs:1579-1619]; the toolkit's button uses 16 px padding, an 8 px glyph gap and a centred label [R crates/lune-ui-core/src/widgets/button.rs:292-340]. The toolkit's metrics win: one widget serves both apps, and the release note says so [D448].
- Lunegit's commit surfaces have radius 6 and a 32 px minimum height [L src/Lunegit.Desktop/App.axaml:485-528]; the preset's `item_radius` is 6. The look follows `Theme::item_radius`.

### Anatomy

- Layout: with `menu` set, the arrow part is the right `arrow_width` of the rect (default `ARROW_WIDTH` 16) and the main part the rest less `gap`; without it the main part is the rect [D448].
- Main part: the content of a button: a lone glyph centred (`glyph_size`, default 16), or a label in `font_base` with an optional 16 px glyph before it, 8 px apart, centred, 16 px padding either side [R crates/lune-ui-core/src/widgets/button.rs:292-340]. A label wider than its room is cut with an ellipsis through `Painter::elide`, the glyph and padding taken off [D448] (D114).
- Arrow part: a chevron of `arrow_glyph` px (default `ARROW_GLYPH` 12), `icon::CHEVRON_DOWN`, or `icon::CHEVRON_UP` when `opens_up`, centred, in the kind's label colour or `color` [D448], [L src/Lunegit.Desktop/App.axaml:485-528].
- Joined (`gap` 0): one shape of radius `item_radius`: the kind's rest fill (clear for Ghost and Secondary), the kind's hover fill on the whole when either part is hovered, pressed or `open`, and on top a second `surface_hover` on the hovered part (`surface_active` pressed), drawn with the outer corners round and the inner ones square; the arrow keeps the second level while `open`. No line between the parts, ever [D448].
- Separate (`gap` above 0): each part is a button of the kind on its own rect with the kind's fills; the open arrow rests on `surface_hover` [D448], [L src/Lunegit.Desktop/App.axaml:485-528].
- Hidden arrow: one `Ui::button_inner_colored` call with the arguments `icon_button` or `button_with` pass, under the same id [D448].
- `menu_place(arrow, opens_up)`: below (above when `opens_up`) the arrow, right edges together, 4 px away; `place` flips it by room [D448].
- `width(p, b, height)`: an icon-only main part is `height` wide, a labelled one `button_width_with`; the arrow adds `gap + arrow_width` [D448].

### States

| state | look | cite |
|---|---|---|
| joined rest | the kind's rest fill (Ghost: none) | [R crates/lune-ui-core/src/widgets/button.rs:167-191] |
| joined, a part hovered | `surface_hover` on the whole and `surface_hover` again on that part | [D448] |
| joined, a part pressed | the whole in `surface_hover`, the part in `surface_active`; no press scale | [D448], [R crates/lune-ui-core/src/widgets/button.rs:167-191] |
| open | the whole in `surface_hover`, the arrow in `surface_hover` on top (separate: the arrow alone) | [D448] |
| separate rest | each part `surface_input` (Primary) or clear | [L src/Lunegit.Desktop/App.axaml:485-528] |
| separate hover, pressed | each part its own `surface_hover` or `surface_active` | [L src/Lunegit.Desktop/App.axaml:485-528] |
| focus-visible | the button ring on the focused part | [widget.button] |
| main disabled | the main part at opacity 0.4, inert; the arrow keeps working | [core.ui], [D448] |
| arrow hidden | exactly `icon_button` or `button_with` | [D448] |

### Transitions

| change | property | kind | duration | easing | reduced | cite |
|---|---|---|---|---|---|---|
| rest ↔ hover | each fill (whole, main part, arrow part) | hover | instant | linear | keep | [D40], [widget.button] |
| focus-visible on/off | ring opacity | focus | fast | linear | keep | [D40], [widget.button] |

Never animated: the chevron, the press (there is no press scale while the arrow is shown), the label's elision.

### Input and focus

- Pointer: each part is a click and focus target; a click on the main part is `main_clicked`, on the arrow `menu = Some(arrow_rect)`; a secondary click stays in `main.secondary_clicked` and `arrow.secondary_clicked` for the app [D292], [D448]. A touch tap at a part's centre activates that part only (`ui_touch_widgets` rules, the 44 pt reach).
- Keys: Enter or Space on the focused main part is `main_clicked`, on the arrow a menu request; Alt+Down (plain Alt, Shift allowed, no Control or Command) on either focused part is a menu request and is consumed; with the arrow hidden it is left to the app's shortcuts. In a disabled scope Enter, Space and Alt+Down are consumed and report nothing [D448], [core.focus].
- Tab stops: two, the main part then the arrow (Shift+Tab back); a disabled main part is skipped [D448], [core.focus].
- Layer: the layer of the page that draws it; the menu it asks for is the app's overlay [D292].

### Retained state

- Transient: the three fill animations and the two focus ring animations, under `id.with("fill")`, `id.with("part")`, `id.with("ring")` and `id.with("arrow")` (the arrow's id) [core.ui].
- Persistent: none.
- App-owned: whether the menu is open (`with_open`), its direction (`with_opens_up`), the look, the names.
- Exit retention: no.

### Accessibility

- Two nodes of `Role::Button`: the main part named `name` (else `label`) and the arrow named by the `menu` string; both focusable with the default action; the arrow is `Expanded` exactly when `open`; a disabled part is `Disabled` [infra.accessibility], [D448].

### Strings

None: the names and the label are app data.

### Gallery scenes

- `split-button-default`: the focal joined button, the icon-only joined "+", the arrow hidden (icon and label) and the separate primary button at 32 high, settled.
- `split-button-hover-main`: the pointer on the focal button's main part, settled.
- `split-button-hover-arrow`: the pointer on its arrow, settled.
- `split-button-open`: the arrow open and the menu (a section label and swatch marks) under it, settled.
- `split-button-open-up`: the separate look near the stage's bottom edge, the chevron up, the menu above, settled.
- `split-button-footer`: a labelled ghost button with an up arrow in `fg_muted`, in a part narrower than its label, so the label ends in an ellipsis, settled.
- `split-button-keyboard`: Tab, Tab, then Alt+Down: the menu opens with its first row lit, settled.

### Painter primitives

- Existing: fill, fill_radii, text, ring (through `paint_content`)
- New: none

### Acceptance

- A hidden arrow records the scene and nodes of `icon_button` and `button_with` at rest, hovered, pressed and focus-visible.
- Layout, events, keys (Alt+Down taken, Control+Alt+Down not), the focus order, the nodes, a disabled main part and a disabled scope.
- Looks on the recorded scene: the joined fills and radii per state, no fill narrower than 2 px, the separate fills, the chevron's direction and size, no press scale.
- The elision of a label wider than its part, and that a label that fits exactly is not cut; a touch tap at each part's centre.
- Tests, bullet by bullet. `crates/lune-ui-core/tests/widget_split_button.rs`: `an_icon_part_with_the_arrow_hidden_is_icon_button`, `a_labelled_part_with_the_arrow_hidden_is_button_with`, `the_arrow_is_the_right_part_and_the_main_part_the_rest_less_the_gap`, `width_is_the_main_part_plus_the_gap_and_the_arrow`, `menu_place_is_below_or_above_the_arrow_aligned_to_its_right_edge`, `a_click_on_each_part_reports_that_part_only`, `enter_and_space_activate_the_focused_part`, `the_default_action_activates_the_part_it_names`, `alt_down_with_either_part_focused_asks_for_the_menu_and_is_taken`, `control_alt_down_and_a_plain_down_are_not_taken`, `with_the_arrow_hidden_alt_down_is_left_to_the_apps_shortcuts`, `a_disabled_main_part_reports_nothing_and_the_arrow_still_works`, `a_disabled_scope_takes_the_keys_reports_nothing_and_marks_both_nodes`, `tab_reaches_the_main_part_then_the_arrow_and_shift_tab_goes_back`, `there_are_two_named_button_nodes_and_the_arrow_is_expanded_exactly_when_open`, `joined_ghost_at_rest_records_no_fill`, `a_hovered_part_takes_a_second_level_on_the_kind_fill_of_the_whole`, `open_with_the_pointer_away_fills_the_whole_and_the_arrow`, `a_pressed_part_records_the_active_fill`, `no_fill_is_narrower_than_two_pixels`, `the_separate_look_is_two_buttons_of_the_kind_with_nothing_over_the_gap`, `the_chevron_points_down_or_up_at_the_arrow_glyph_size`, `a_label_wider_than_its_part_is_cut_with_an_ellipsis_inside_the_part`, `a_rect_of_exactly_the_width_needed_cuts_nothing`, `a_touch_tap_at_each_parts_centre_activates_that_part_only`; `crates/lune-ui-core/tests/widget_rules.rs::no_widget_opens_a_menu`; `crates/lune-ui-core/tests/c4.rs` (`m10`).

### Build

- Milestone: M12 (profile menu widgets)
- Depends on: widget.button, overlay.menu, core.focus, core.ui, infra.accessibility
- Done (D47, M11): tests `crates/lune-ui-core/tests/widget_split_button.rs::an_icon_part_with_the_arrow_hidden_is_icon_button, crates/lune-ui-core/tests/widget_split_button.rs::a_labelled_part_with_the_arrow_hidden_is_button_with, crates/lune-ui-core/tests/widget_split_button.rs::alt_down_with_either_part_focused_asks_for_the_menu_and_is_taken, crates/lune-ui-core/tests/widget_split_button.rs::a_disabled_scope_takes_the_keys_reports_nothing_and_marks_both_nodes, crates/lune-ui-core/tests/widget_split_button.rs::a_hovered_part_takes_a_second_level_on_the_kind_fill_of_the_whole, crates/lune-ui-core/tests/widget_split_button.rs::the_separate_look_is_two_buttons_of_the_kind_with_nothing_over_the_gap, crates/lune-ui-core/tests/widget_split_button.rs::a_label_wider_than_its_part_is_cut_with_an_ellipsis_inside_the_part, crates/lune-ui-core/tests/widget_split_button.rs::a_touch_tap_at_each_parts_centre_activates_that_part_only`; page `split-button`; unverified here: none.

## Open questions

- None.

## Notes for the planner

The tab strip's own "+" is drawn through this widget (the plan's step 3), so the strip's "+" and a standalone split button share one look. `Content`, `paint_content` and `button_inner_colored` in `button.rs` are `pub(super)` for it.
