# Architecture

State after the library pass (M11 closed the program): the toolkit is five crates. A pure core (`lune-ui-core`, no
dependencies) holds the painter, the display list, the per-window `Ui` frame, the motion system,
the string table, the semantic tree, widgets, the theme and the four seam types; three adapter
crates implement the seams on wgpu and cosmic-text, winit and the OS glass; the facade `lune-ui` re-exports
all of them under the module paths the toolkit has always had (D9, D24 to D38). The code moved from
Luneterm 296cfdc's `crates/lune-ui` in M1 (D10), was cut along its seams in M2, and gained the `Ui`,
motion, strings and accessibility data in M4 (D59 to D80), and in M5 gained the shared pieces every later component
reuses: layout helpers, the scroll area and virtualized list, popover and tooltip, the text editing engine with IME,
in-window drag and drop, the shortcut registry, seven painter primitives and the `ImageStore` seam (D91 to D109). M6 added the
controls and chrome (D113 to D136); M7 the overlays and containers: a sixth layer for an overlay above a dialog, the
flyout, toasts, the command palette, the page, panel, sidebar, side panel, icon rail, split panes, tree view and settings
page (D137 to D154). M8 added the data views: the table on the list frame, the bar and pie charts with value
transitions, the lane graph row and the kanban board with its drag across columns (D160 to D174). M9 added the text views: a
code editor over a line-indexed document (`CodeDoc`, one editing engine generic over the text it edits), the code block, the markdown
preview on virtual blocks and the diff view, unified and split on the list frame (D177 to D199). M10 finished the infra and platform layer: a
bounded JSON reader, theme files (the glass moved into `Theme`, a swap is a hard cut) and locale catalogs, file-drop events and the
platform keymap, the OS clipboard (`arboard`), an AccessKit bridge behind a cargo feature, and the tray icon (a CPU raster) with the
flyout and the menu in windows of their own (D204 to D227). M11 closed the program (D234 to D245): the window's caption buttons
through the `Ui` (`widgets/caption.rs`, the page `window`), `Gpu::is_lost`, the key readers that leaked or took a chord, a 1.5x scene,
the rustdoc bar, the done-standard audit of the whole catalogue with the check that keeps it true (`apps/gallery/src/catalogue.rs`),
and the vendored snapshot (`scripts/export-snapshot.sh`, `docs/consuming.md`). The library pass after the gallery showcase (D255 to D282) did the
glass over again and the review's faults: a draw layer per overlay and a blur per glass request, so a glass surface frosts what is directly behind it
(D256, D257); frost, and the window's own background as the only draw that replaces what is below (D258); one glass surface for every popup, list, card
and toast (D260, D261); an inactive window that stays glass (D262); frame values for noise, luminosity and blur limits (D264); `Painter::on` that keeps
the clip (D265); small APIs (D266, D267); buttons, the tab shine, the tree look, one selection routine and the rail badge, tooltip and key-value copy
(D269 to D275); and the faults of items 22 to 44 (D276 to D281).

## Workspace layout

| Path | What |
|---|---|
| `crates/lune-ui-core` | Pure core: painter, `Scene`, `Ui` frame, motion, strings, semantic tree, widgets, theme, `TextSystem`, `RawInput`/`FrameOutput`, `Backdrop`, fakes. No dependencies |
| `crates/lune-ui-wgpu` | wgpu renderer and text: one shared `Gpu` (which is also the `ImageStore`), per-target `FrameRenderer`, `WindowSurface`, dumps, `TextCache`, `GlyphRasterizer`, the vendored glyph renderer (`glyph`) |
| `crates/lune-ui-winit` | winit adapter: input translation, output application, glass window attributes |
| `crates/lune-ui-platform` | OS glass (`Material`) per platform, the tray item, the popover window; the only crate with `unsafe` |
| `crates/lune-ui` | Facade: `lib.rs` only, re-exports the four crates at the old paths |
| `apps/gallery` | A page registry (legacy Painter-API pages and `Ui` pages), a glass window that is the showcase (`showcase/`, below), `--dump <dir>` (offscreen PNG frames on a headless device, no window), `--list`, `--bench` (frame-time probes). App code, outside `crates/` (D12): it bundles fonts |
| `apps/demo` | The phone app (D338, D416, D417; it also runs in a browser, D426, `docs/web.md`): three tabs built only from the toolkit's public components (Home: a nav stack of a pull-to-refresh list of swipe rows, a detail page and a bottom sheet; Cards: a pager; Settings: toggles and a slider), touch on. Its screens are pure functions of the app's state (`showcase.rs`), shared by the window (`lib.rs`), the headless `--dump` (`dump.rs`) and the tests. `--demo` plays its showcase tour through `RawInput.events` (`--loop`, `--touches`, `--exit-after-demo`; `docs/demo-mode.md`); `--dump <dir>` writes five PNGs headless, or one per mark with `--demo`; the probe flags (`--probe`, `--frames`, ...) keep the M1 and M4 checks. Builds for the desktop, the browser (`wasm32-unknown-unknown` on a `<canvas>`, WebGPU with a WebGL2 fallback: `src/web.rs` is the shell an app copies, `web/index.html` its page; `scripts/web-build.sh demo`, `scripts/web-run.sh demo`), iOS (`aarch64-apple-ios`, `-sim`) and Android (`android_main`, D420 to D423: its manifest is `android/AndroidManifest.xml`, and `scripts/android-emu.sh` writes the launch arguments to the app's `files/launch-args`, which `android_main` reads and deletes, D4). Its toolkit calls go through the facade `lune-ui`; see `docs/mobile.md` |
| `tools/dump-compare` | Compares two dirs of PNG frame dumps pixel by pixel (the pixel gate's compare tool) |
| `scripts/` | Gates and generators, see "Boundary rules" and "Pixel gates"; `export-snapshot.sh` writes the snapshot an app vendors (D239) |
| `docs/consuming.md` | How an app takes the toolkit in before a remote exists: what the snapshot holds, the app's duties, the release size, the migration map from Luneterm 296cfdc |
| `docs/components/` | Catalogue, one file per component; `docs/components/INDEX.md` is generated |
| `licenses/`, `THIRD_PARTY_NOTICES.md` | Licence texts and the per-asset notice rows |

Scripts: `scripts/check-boundaries.sh` (rules 1 to 12, see below; fixed-string exceptions in
`scripts/boundaries.allow`), `scripts/gen-component-index.sh` (catalogue index; `--check` is in the
gate), `scripts/pixel-gate.sh`, `scripts/pixel-gate-luneterm.sh`, `scripts/check-targets.sh`, `scripts/export-snapshot.sh`, `scripts/android-emu.sh` (the demo's APK and its emulator run, D420 to D423; not in the gate).

## Crates and modules

The app owns the winit event loop; no crate starts one or reads the clock or the environment (the
app passes time, sizes, fonts, theme, scale and hit values in), so frames are deterministic.

### `lune-ui-core` (`crates/lune-ui-core/src/`)

| Module (file) | Purpose | Key items |
|---|---|---|
| `color` (`color.rs`) | Straight-alpha colour and blend helpers | `Rgba = [u8; 4]`, `premul`, `over`, `with_alpha` |
| `theme` (`theme.rs`, `theme/file.rs`) | Theme tokens widgets read; the dark preset; since M10 the three glass layers travel in the theme (`Theme.glass`) and a theme file overlays it. `theme.rs` holds the key table (Lunegit's names, one macro: `COLOR_KEYS`, 47 keys, and the key-to-field `match`); `theme/file.rs` the loader (D207 to D209) | `Theme`, `ThemeGlass`, `DARK`, `lunegit_dark::{THEME, WINDOW, PANEL, CARD, ...}`, `Theme::from_json`, `ThemeFile`, `Skip`, `ThemeError`, `AcrylicLevel`, `Theme::with_acrylic`, `COLOR_KEYS` |
| `json` (`json.rs`) | The bounded JSON reader for files a user can edit (D204): strict, recursive descent bounded by the depth limit, linear work, a leading byte-order mark skipped, an integer above 2^53 flagged inexact; the loaders choose what to forgive | `parse`, `Value`, `Number`, `JsonError`, `JsonErrorKind`, `MAX_INPUT` (1 MiB), `MAX_DEPTH` (16), `MAX_STRING`, `MAX_KEY`, `MAX_MEMBERS`, `MAX_VALUES` |
| `tray` (`tray.rs`) | The tray's pure half (D218 to D221, D226): the icon rastered on the CPU by signed distance (a transparent ring, a coloured dot), where the flyout and the menu go from the icon's rect, and the click rules | `icon_bitmap`, `TrayBitmap`, `TrayState`, `GlyphTone`, `bar_from_tray`, `place_surface`, `TraySurface`, `TrayToggle`, `TrayAction`, `tray_surface`, `TrayPlatform` |
| `desktop` (`desktop.rs`) | The desktop in one unit (D309, D311): `i32` desktop units are the OS's own global space (physical px on Windows and X11; points from the primary display's top-left, y down, on macOS), the monitors with their work areas, popup placement in desktop units, and window shapes; pure | `DesktopPoint`, `DesktopRect`, `Monitor`, `to_units`, `monitor_at`, `place_popup`, `WindowShape`, `ShapeError` |
| `dock` (`dock.rs`) | Docking maths over desktop rects, with no window type (D310): touching edges, transitive docked sets, snapping, and the group drag as the pointer's travel since the press | `touching`, `docked_sets`, `docked_with`, `snap`, `DockDrag` |
| `acrylic` (`acrylic.rs`) | Avalonia acrylic colour math and the noise opacity | `AcrylicColors`, `NOISE_OPACITY` |
| `paint` (`paint.rs`, `paint/path.rs`) | Immediate-mode painter: seven layers, clip and rounded clip (`push_clip_rounded`), a transform stack (D66) and `push_translate`, the seven M5 primitives (image, rotate, dash, rounded clip, sector, path fill, arc; D105), hit regions generic over the app's hit type `H` and tagged with the overlay they belong to, an op recorder (`start_recording`, `take_recording`, replayed by exit painters), faded acrylic (on the fixed `Base` layer only: above it, or in an overlay, `acrylic` is a `frost`, D258), `acrylic_radii` (one radius per corner), `frost` and `frost_radii` (a premultiplied over-fill with noise), `fill_joined` (parts triangulated alone, one fringe round the outline; D272), `clip_rect`, `backdrop_with` (the glass's own layer, sigma and saturation; every request stands, D257), `on` (the layer only: the clip stack stays, D265) and the crate-private `enter` (an overlay's own draw layer, D256), `stroke_sweep` and `stroke_comet` over `StrokeStyle.mode` (the busy cue's conic arc and dash, D122), `linear`, `radial` (with `Falloff`) and `shadow` (per-pixel gradients and an analytic soft shadow, `Shape` kinds 2 to 4, dithered by the renderer; D323 to D326), `Painter::elide` (see `text`); builds a `Scene`; holds `&mut dyn TextSystem` | `Painter<H>`, `Rect`, `StrokeStyle`, `Xform`, `Ops` |
| `scene` (`scene.rs`) | The display list: plain data plus the draw-order contract | `Scene`, `Layer`, `LayerGeometry`, `Shape`, `Acrylic` (a shape and its opacity, D61), `StrokeVertex`, `TextItem`, `CustomItem`, `BackdropRequest` (rect, radius, alpha, `sigma`, `saturation`; a `Layer` holds its own), `ImageItem`, `RoundClip`, `LayerId` (Base, Page, Popup, Modal, Raised, Outside, Toast; D54, D137, D259), `OverlayLayer` (an overlay's own layer, D256), `LAYER_COUNT` (7), `SCENE_LAYERS`, `Scene::in_order`, `Scene::merged`, `Scene::backdrops`, `Scene::floor`, `FrameParams` (with `noise_opacity` and `blur: BlurLimits`, D264) |
| `text` (`text.rs`) | Text specs and the text seam, with the caret, hit, line and segment queries (D86, D94) | `TextSystem` (`prepare`, `measure`, `caret`, `hit`, `lines`, `segments`), `TextKey`, `Spec`, `Style`, `Font`, `CaretPos`, `LineSpan`, `Unit`, `elide` (D114: one line cut on a grapheme boundary, U+2026 in the last kept run's style, found by binary search over `caret`; a spec that fits comes back unchanged) |
| `text::rendering` (`text/rendering.rs`) | How glyphs are rasterized: the setting an app passes per frame and the values one glyph is rasterized with; pure (D296) | `TextRendering` (`SMOOTH`, `OFF`), `StemDarkening` (`MACOS`), `GlyphParams` |
| `input` (`input.rs`) | The input seam: what the app hands in, what the toolkit asks back | `RawInput`, `Event` (with `Access`, `ClipboardText`, `ClipboardUnavailable` and, since M10, `FileHover`, `FileHoverCancelled`, `FileDrop`: a `PathBuf` and the last pointer position, nothing opens the path; D211; and `Touch(TouchEvent)`, `SafeArea` and `KeyboardInset`, which `Ui::begin` reduces to the one-pointer path (the primary touch is a primary press, other touches never reach the pointer, the mouse copy of a touch is dropped for 500 ms; `Ui::pointer_kind`, `safe_area`, `keyboard_inset`; D343 to D345; the pointer machine tells a touch press from a mouse press: a 10 px slop instead of 4, a 500 ms long press as `secondary_clicked`, the release velocity `Ui::release_velocity`, and the two-touch reading `Ui::pinch` with `ui::Pinch`; D348; a touch pan is arbitrated at the slop crossing against the last frame's hits, as the wheel is: `HitRecord` gains `drag_axes`, `pan_axes` and `moving`, `Ui::set_drag_axes` is the one public claim, and the topmost region with content on the dominant axis takes the touch from a pressed widget that does not claim that axis, D349; mobile M5, D361 to D363, for a touch press only: `touch_target` picks the widget with a 44 pt target (hit only), focus moves on the tap rather than the press, a drag out of a long press dismisses the menu it opened, and a finger resting on a tooltip's anchor shows it)), `Key`, `NamedKey`, `Modifiers`, `ImeEvent`, `FocusEvent`, `Keymap` (`MAC`, `PC`; D92), `FrameOutput` (with `repaint`, `clipboard`, `tree`, `focused`, `cursor`, `ime_area`, `fired`), `Repaint`, `ClipboardRequest`, `WindowCommand`, `CursorIcon` (with `ALL`), `printable` |
| `playback` (`playback.rs`) | Scripted input in app time (D415, R-core-13): a `Script` of timed gestures, raw events and named marks; a `Player` that appends the events due at the app's time to `RawInput.events` and hands back the next frame time (`Advance.next`, for `Ui::request_repaint_at`); an opt-in indicator for the scripted contacts. Nothing reads a clock; a gesture expands into touch samples every 8 ms, so the events are the same at any frame rate | `Script` (`tap`, `press`, `swipe`, `drag`, `wait`, `event`, `mark`, `end_hold`), `Player` (`advance`, `pause`, `resume`, `with_repeat`, `contacts`), `Advance`, `Contact`, `draw_touches` |
| `image` (`image.rs`) | The picture seam: the app decodes, registers by id, releases explicitly; fit geometry | `ImageStore` (`register`, `release`, and since 0.6.0 `update`, a rect written in place), `ImageData`, `ImageId`, `ImageError`, `Fit`, `ImageAlign`, `ImagePart`, `Sampling`, `ImageDraw`, `image_rect` |
| `layout` (`layout.rs`) | Pure stack, row, column and grid helpers: rects out, nothing drawn or stored (D108) | `stack`, `row`, `column`, `grid`, `Size`, `Align`, `Insets`, `Track` |
| `shortcuts` (`shortcuts.rs`) | The scoped chord registry, resolved by the frame (D93) | `Shortcuts`, `Binding`, `Chord`, `Scope`, `CommandId`, `Chord::hint` |
| `text_edit` (`text_edit.rs`) | The pure text editing engine: caret, selection, undo, clipboard commands, preedit; offsets in chars (D95) | `TextEdit` (`takes`), `EditCommand`, `EditOutcome`, `EditFlags`, `EditLayout` (`lines_near`), `SpecLayout`; since M9 the engine edits through `EditText` and `EditBuffer`, implemented for `str`, `String` and `CodeDoc` (D180) |
| `code_doc` (`code_doc.rs`) | The code editor's document (D179): one `String` and a line index, verbatim, with `\n`, `\r\n` and a lone `\r` ending a line; an edit costs O(log lines) | `CodeDoc` (`new`, `text`, `set_text`, `line_count`, `line`, `line_of`), implements `EditText` and `EditBuffer` |
| `drag` (`drag.rs`) | The in-window drag machines and their `Ui` glue (D89, D104) | `ReorderDrag`, `FreeDrag` (with `pressed`), `Metrics`, `Strip`, `Column`, `DropResult`, `FreeResult`, `paint_drop_line`, `edge_step` (the auto-scroll zone math, shared by the strip and the board; D168) |
| `backdrop` (`backdrop.rs`) | The material seam; `Material::Custom(OsMaterial)` is the data-driven OS glass (D285), `Material::os_material` gives every variant's descriptor | `Backdrop`, `Material`, `OsMaterial`, `MacosMaterial`, `WindowsMaterial`, `VibrancyEffect`, `MaterialState`, `MaterialAppearance`, `LiquidStyle`, `BackdropKind`, `GlassLayer` |
| `window` (`window.rs`) | Edge resize, double click, the caption buttons' Painter form and their shared geometry (no windowing type) | `ResizeEdge`, `edge_at`, `DoubleClick`, `caption_buttons`, `CAPTION_BUTTON_WIDTH` |
| `widgets::caption` (`widgets/caption.rs`) | The caption buttons through the `Ui` (D240): hover through the `hover` kind, `caption_close_hover`, nodes named from `luneui.window.*`, no Tab stop; the app turns the answer into a `WindowCommand` | `Ui::caption_buttons`, `CaptionButton`, `CaptionOptions` |
| `icon` (`icon.rs`) | Codicon codepoints as Nerd Font glyphs; no font file bundled | `glyph`, `ADD`, `GEAR`, `CHECK`, ... |
| `ui` (`ui.rs`, `ui/{access,animate,focus,id,keys,overlay,pointer,response,store}.rs`) | The per-window frame (see "The `Ui` frame" below) | `Ui`, `UiStore`, `FrameConfig`, `WidgetId`, `Response`, `Sense`, `OverlayOptions`, `OverlayFrame`, `OverlayPhase`, `Dismissal` |
| `access` (`access.rs`) | The semantic tree and the actions that come back; plain data the `Ui` fills and routes | `Node`, `SemanticTree`, `Role` (37), `State` (15), `Action` (10), `Value`, `AccessAction`; `Node.level` (a tree row's depth + 1) |
| `motion` (`motion.rs`, `motion/{easing,tween,transition,tokens,conformance}.rs`) | Closed-form motion: every value is a function of the app's `Time` and stored parameters; the 60 Hz conformance harness | `Time`, `Easing`, `Tween`, `Spring`, `Keyframes`, `Transition`, `Token`, `Kind`, `Motion`, `MotionTier`, `MOTION`, `conformance` |
| `strings` (`strings.rs`) | The string table: keys, `{n}` and `{n:spec}` placeholders, the toolkit's defaults; since M10 a locale file loads as a `Catalog` (strict: an unknown `luneui.` key fails the file, D210), overlays a table, and a template can be audited with the scanner the formatter uses | `StringTable` (`overlay`, `iter`), `DEFAULTS`, `ArgFormat`, `DisplayFormat`, `format_template`, `Catalog`, `CatalogError`, `audit_template`, `TemplateAudit` |
| `widgets` (`widgets/<name>.rs`, `widgets/mod.rs`) | One file per control, generic over `H` for the Painter API; each has a `Look`, a `paint` function, the old function as a wrapper and a `Ui` method (D60) | `button`, `toggle`, `checkbox`, `label`, `combo`, `stepper`, `field` (text field with its variants), `text_area`, `input_box` (shared look), `focus_ring`, `scroll_area`, `scrollbar`, `virtual_list`, `popover`, `tooltip`; M6 added `badge`, `status_dot`, `verdict_row`, `progress`, `spinner`, `callout`, `stat`, `kv_list` (with `selectable`, the read-only selectable text of D125), `row`, `list_row`, `form_field`, `steps`, `nav_item` (`Ui::nav_list`), `radio_group`, `star_rating`, `slider`, `filter_bar`, `search_picker`, `tab_strip`, `toolbar`, `banner` (with the empty state) and `tone` (the one tone recipe, D129); `button` gained `Ghost`, `ButtonOptions` (`Ui::button_with`) and `IconButton` (`Ui::icon_button`, D116); M7 added `flyout` (`Ui::flyout`), `toast` (the `Toasts` model, `Ui::toasts`, `Ui::toast_history`), `command_palette` (`Ui::command_palette`), `page` and `panel` (`Ui::page`, `Ui::panel`: one closure called per slot), `sidebar`, `side_panel` and `icon_rail` (`Ui::sidebar`, `Ui::side_panel`, `Ui::icon_rail`), `split_panes` (`Ui::split_panes`, `Ui::split_state`), `tree_view` (`Ui::tree_view`, `Ui::tree_state`) and `settings_page` (`Ui::settings_page`); M8 added `table` (`Ui::table`, `Ui::table_state`, `Ui::table_selection`: the list frame with a header, sort requests and tones; `virtual_list` gained a crate-private `ListStyle`, D161), `bar_chart` (`Ui::bar_chart`), `pie_chart` (`Ui::pie_chart`), `lane_graph` (`Ui::lane_graph_row`, a stateless `paint`) and `kanban_board` (`Ui::kanban_board`, `landed_index`); M9 added `text_lines` (`HighlightSpan`, `Highlighter`, `PlainHighlighter`, the rich-line spec and `range_boxes` across runs), `code_editor` (`Ui::code_editor`, `Ui::code_line_rect`: lines on `RowHeights` and the scroll area, read-only or editable, wrapped or not, synced panes), `code_block` (`Ui::code_block`, `code_block::height`: the same frame read-only with a copy button), `markdown` (`Ui::markdown` over the `MdBlock` model: top-level blocks as virtual rows) and `diff_view` (`Ui::diff_view`, `pair_rows`, `widest_chars`: the list frame, twice for split); 0.7.8 added `ring_gauge` (`Ui::ring_gauge`, `RingGaugeOptions`, `RingSegment`: coloured arc segments end to end with a centred text, D435), `sparkline` (`Ui::sparkline`, `SparklineOptions`, `SparkStyle`: a history as a line or bars, an optional mirrored series, D436), `battery` (`Ui::battery`, `BatteryOptions`, `level_color`, D437) and, in `kv_list`, `KvRow` and `Ui::kv_rows` (a legend swatch before a key, D438); M10 added `Ui::flyout_window` and `Ui::menu_window` (the flyout's and the menu's body filling a window of its own over `Ui::popover`, D220) and the public `menu_size`; the library pass added `selection` (`selection::paint`, the one selection drawing, D272), `shine` (the tab title's light, D270), `Ui::flyout_window_in` and `Ui::menu_window_in` (an area of the window, D266); mobile M6 added `nav_bar` (`Ui::nav_bar`), `tab_bar` (`Ui::tab_bar`), `bottom_sheet` (`Ui::bottom_sheet`), `nav_stack` (`Ui::nav_stack`, `Ui::nav_stack_pop`), `pager` (`Ui::pager`), `swipe_actions` (`Ui::swipe_actions`) and `pull_to_refresh` (`Ui::pull_to_refresh`), one module each (D370 to D375), and the crate-private `gesture_track` (the `Track` and `Ui::pan_region` the seven share, D369) |
| `widgets::menu`, `dropdown`, `dialog` | The overlays: the old Painter functions and `Ui::menu`, `Ui::dropdown`, `Ui::dialog` on the overlay stack; M7 added `menu_with` (`MenuOptions`, `MenuPlace`: anchored menus and the node name; rows `MenuRow::Entry` and `Header`; one highlight), `dropdown_with` (`DropdownOptions`: `max_rows`; the list is the one glass surface, D260), `dialog_with` (`DialogOptions`: `DialogWidth::{Confirm, Form}`, scrim blur (on by default, D261), disabled confirm) and `dialog::modal_host`, which the palette shares | `menu`, `MenuRow`, `MenuItem`, `menu_open_anim`; `dropdown`; `dialog`, `Dialog`, `DialogGlass`, `Cancel` |
| `chrome` (`chrome.rs`) | Tab chrome outline geometry | `outline`, `TabSpan` |
| `testing` (`testing/`) | Fakes and contract suites of the seams, public so apps can use them | `RecordingRenderer`, `FakeText`, `text_system_contract`, `FakeImages`, `image_store_contract`, `ScriptedInput`, `scripted_input_contract`, `NullMaterial`, `backdrop_contract`, `UiHarness`, `hit_regions` and `HitRegion` (a projection of a frame's hit list, D266), `flattened`, `fill_shapes` and `fill_covers` (the bounds of a joined fill, D272) |

`lib.rs` re-exports `Backdrop`, `BackdropKind`, `GlassLayer` and `theme::lunegit_dark`. Tests: unit
tests in the modules and the files under `tests/` (`window`, `painter`, `motion`, `strings`, `ui_*`,
one `widget_*` file per control, and `c4`, the cross-widget contract suite, with a section for the M6 set, one for the M7 set, one for the M8 set (the table, both charts, a lane graph row and the board in one frame) one for the M9 set (the block, the editor, the document and the diff in one frame, unified and split) and one for M10 (the theme reach audit: a theme with every colour field distinct drawn through the controls and a spread of other widgets, and no fill or text may hold a preset colour): roles, names and states of every interactive widget in one frame, accessibility actions, one tab stop per composite, the disabled walk, idle at rest, and the overlays over a dialog); none needs a
GPU or a window.

### The `Ui` frame

A `Ui` is built per window and frame from the window's `UiStore` (the state that outlives a frame),
the frame's `RawInput`, a `FrameConfig` (theme, motion tier, string table, `ArgFormat`) and a
`TextSystem`. `Ui::finish` returns the `Scene` and a `FrameOutput` whose `repaint` says when to draw
again (`Idle`, `Now`, or `At(time)`), with the cursor, the input-method area, clipboard requests, semantic
tree, focused widget and the shortcut commands that fired. `FrameConfig` also carries the `Keymap` and the
`Shortcuts` table (D92, D93). A busy loop (a tab's shine, a spinner, an indeterminate bar) asks with `Ui::request_busy_frame` and reports `At` on the grid of `FrameConfig::busy_cadence` when nothing else is in flight, never `Now` (D298).

- Ids: `WidgetId` from app keys under scopes (`ui.id`, `ui.scope`); the same key path is the same id
  from frame to frame.
- Hits resolve against the previous frame's regions (the Painter's rule), with this frame's events in order.
  Regions from `ui.interact` and from raw `Painter::hit` calls share one layered list, so widgets of
  both APIs mix in a frame; `painter.hover` is the hovered id (D61). A press captures the pointer
  until release.
- State: `UiStore` keeps typed entries per `(WidgetId, TypeId)` in ordered maps (no random hasher,
  D62). Transient state lives while the widget is drawn; persistent state lives while the widget is
  drawn or a keep-alive scope on its chain is live (`keep_alive`, `mark_alive`, `end_keep_alive`,
  D63). Animated values (`animate_f32`, `animate_color`) are a retargetable `Transition` per id,
  resolved through the theme's motion tokens and the frame's tier.
- Overlays (`Ui::overlay`, used by `menu`, `dropdown`, `dialog`): a stack in open order, each on the
  layer it names, with its own focus scope and a phase (Opening, Open, Closing) whose progress is
  linear and mapped to the look by the overlay (D64). A modal overlay captures hover, press, scroll,
  keys and actions for everything below; Escape and an outside press dismiss only the top overlay
  that allows it, and a light-dismiss press is consumed (D77). The Ui never closes an overlay: the app
  stops calling it. Each called frame an overlay hands the Ui an exit painter built from owned inputs
  (with the app's content recorded as painter ops), and the Ui keeps drawing it through the close
  motion (D65).
- The `Raised` layer (D137, amended by D255 and D263): an overlay that opens while a modal is active is put on `LayerId::Raised` (between
  `Modal` and `Outside`) when it asks for `Popup` or `Modal`, and `Ui::overlay` keeps it there only while an older modal is on the stack (open,
  opening, or closing with its exit not over); then it drops to the layer it asked for. So a popover, tooltip, combo list, search picker, menu or
  nested dialog over a dialog draws and takes input on top, a dialog that replaces another is on `Raised` only during the first one's exit, and a
  popover held after its parent closed is under a dialog opened since; no widget asks for it. "Above" is one order, `(layer, tag, index)`, for the
  hit tests (`topmost`) and for `pointer_in` and `pointer_over` (D263). Overlays stacked further each draw on a draw layer of their own in open
  order, so a later one hides what it covers (D256). A toast is not an overlay record: `Ui::toasts` draws on `Toast` directly and a press on a `Toast` hit is
  never an outside press, moves no focus, and an accessibility action on one dismisses no overlay and takes no focus
  out of a modal (D146). `Ui::overlay` also pauses any enclosing `record`, so a dialog's exit replay does not
  draw the overlays opened in its body (D139). An overlay opened inside `with_enabled(false, ..)` draws, and exits, at the scope's alpha (D277).
- `Outside` (D259): `Ui::outside_modals` runs a closure on `LayerId::Outside`, above `Raised` and below `Toast`, for a
  surface that stays live and undimmed under a modal (the gallery's sidebar and settings pane). A modal's dim, blur and
  input block do not reach it, at any modal depth: its hits are on a layer above any modal's, and a blurred scrim's
  request is a stop before the layer is drawn. It switches the painter through saved state, so the caller's clip and
  transforms apply inside and come back after; it is not recorded, so it belongs at a shell's top level, not inside
  `Ui::record`. A `Popup` or `Modal` overlay opened inside it stays on `Outside`, above the scope's own drawing by tag;
  a drag ghost from `Outside` goes to `Toast`. Keys are unchanged: Tab stays in the modal, Escape goes to it.
- Disabled scope (D140): `Ui::node` inside a disabled scope (`with_enabled(false, ..)`) sets `State::Disabled` and
  clears `Focusable` and the actions, so a group node cannot be forgotten; a widget consumes its keys first and gates
  after (`Ui::activation_keys`), so a disabled widget keeps its keys from the shortcuts. Not every reader does yet:
  "Disabled keys" below is the one list.
  `testing::disabled_violations(tree, root)` walks a subtree for a node that broke the rule.
- Focus: scopes with a tab trap, initial focus, and restore on close (D72); keys are consumed by id
  (`consume_key`); a focused widget that is not registered for a frame loses focus unless a live
  keep-alive scope covers it.
- Roving focus (D113): `Sense.skip_tab` marks a focusable region that is not a tab stop; `Sense::CLICK_ROVE` is
  that and a click. A composite with one stop (the radio group, star rating, nav list, tab strip) gives
  `Ui::rove_stop(items, active)` its children, `(id, enabled)` in order, and the index of the current
  selection: the stop is the focused child, else the active child if enabled, else the first enabled one;
  that child registers with `Sense::CLICK_FOCUS` and the others with `CLICK_ROVE`. `Ui::rove_keys(items,
  RoveAxis, wrap)` moves focus with the arrows and returns the new index; `Ui::rove_focus(id)` focuses a
  child and keeps the ring. `tab_stops` also lists the focused child, so Tab from a child that stopped
  being the stop continues in call order, and `FocusState.roves` holds each composite's children so
  Tab skips the others. The stop is derived each frame; nothing stores a cursor.
- Focus input (D91): the frame keeps the keys (named and character, with modifiers and repeat), typed text,
  IME events and clipboard answers as one ordered list; `ui.focus_events(id)` hands the focused widget its
  entries in arrival order and `ui.consume_focus_event(i)` takes one, so a widget sees Backspace then
  "x" in the order they came, and what no widget took is left for the shortcuts. `consume_key` reads the
  same entries; `consume_key_while_pressed` serves a drag's Escape. `Response` also reports the press
  (`press_started`, `press_pos`, `press_count`, `press_modifiers`); `ui.set_cursor` and `ui.set_ime_area` fill the
  frame's output.
- Keymap (D92): `Keymap::MAC` and `Keymap::PC` say which modifier is primary, which moves by word and
  which way a word motion lands; the app picks one (the gallery's scripted scenes use `MAC`).
- Shortcut phases (D93): the preempt phase runs at begin over the top input-taking overlay's scope and
  the global scope, before Escape and Tab take the key; the bubble phase runs at finish over the focused
  widget's scope outwards, the overlays top-down down to the modal, then global, once every widget had its
  chance. One binding fires per press, in table order; a fired command makes the frame `Repaint::Now`
  and lands in `FrameOutput::fired`.
- Scrolling and lists (D96 to D100): `Ui::scroll_area` keeps `f64` offsets per id, wheel and trackpad
  motion, scroll-into-view (`Reveal::Center` or `Nearest`), follow-tail and the overlay scrollbar;
  `Ui::virtual_list` builds only the rows in view on an untranslated area, with keyed selection.
- Overlays above the page (D101, D102): the pure `place` computes a rect (side, alignment, gap, margin,
  flip, shift, overflow) for the popover, the tooltip, the dropdown and the menu; `Ui::popover` is a
  non-modal Popup overlay with light dismiss, `Ui::tooltip` shows after 800 ms of hover or on focus.
- Text editing (D87, D88, D103): `text_field_with` and `text_area` sync a `TextEdit` kept in the store,
  map the focus events to `EditCommand`s, and draw the selection, the preedit and the caret from the
  engine's display string; `text_edit` holds no frame state of its own.
- Drag and drop (D89, D104): `Ui::drag_gesture` and `free_drag_gesture` feed the machines from a `Response`;
  `drag_offset` and `drag_dim` animate the items; the app applies a `Commit` or a `Drop`.
- Accessibility: widgets emit `Node`s (`ui.node`, `ui.node_container`); the tree of the previous frame
  routes `AccessAction`s as pointer or key input (D71). `FrameOutput::tree` carries the tree out.
- Strings: `ui.tr(key)` and `ui.tr_fmt(key, args)` read the table, then the toolkit default, then the
  key (D70).

Frames stay deterministic: time, input, theme, tier and strings all come from the caller.

### Disabled keys

The one list of which key readers hold D140's rule (D159). STATE, `CLAUDE.md` and DECISIONS point here and restate
none of it. The rule: a widget that holds the key focus when its scope turns disabled (`with_enabled(false, ..)`) takes
every key it takes when enabled and acts on none, so none reaches a shortcut. Focus stays on it. A widget disabled before
it had focus gets no key, so a test that never focuses it proves nothing here.

How it was made, at 406f780. The readers are every call in `crates/lune-ui-core/src` of `consume_key`,
`consume_plain_key`, `consume_key_while_pressed`, `focus_events`, `activation_keys` and `rove_keys`; no other library crate
calls them, and Tab and Escape are the frame's, at begin, so they are not in the table. Each reader then ran one probe in a
scratch copy: focus it, disable it, press one of 27 keys with one binding on that key (14 named, 7 with Shift, a letter,
Command with A, C, V, X, Z), against the same run enabled. A key that fires nothing enabled is a key the reader takes;
a Shift form counts as its key below. Each run needs F5, which nothing takes, to fire: a `Global` binding is never
offered under a modal, so it cannot fail there, and the dialog and the palette run on `Scope::Overlay`.

Re-run for M8 (the same call patterns plus `consume_synthetic_key` and `consume_focus_event`, over `crates/lune-ui-core/src`
at the M8 tip, the search first run on a known-absent name to see it report nothing): against the M7 tip, `table.rs` (two
calls) and `kanban_board.rs` (four) are new, and `combo.rs` went from three calls to one (D160). `bar_chart.rs`, `pie_chart.rs`
and `lane_graph.rs` have none. The new rows below come from those calls, each with a test and a mutant, not from reading.

Re-run for M9 (the same call patterns over `crates/lune-ui-core/src` at the M9 tip, per-file counts by `rg -c` against a
`git archive` of the M8 tip 2474248; the search first run on a known-absent name, `consume_zzq_absent_key`, which printed 0
lines, and on `rove_keys`, which printed its files): `field.rs` went from 5 calls to 6 (`run_events`, D177) and `markdown.rs` from
none to 2 (`activation_keys` in the link regions, Enter and Space, and in the task box, Space). `code_editor.rs`, `code_block.rs`
and `diff_view.rs` call none: the editor and the block's text run on `begin_edit_with`, so on `run_events`; the copy buttons and
the hunk actions are hosts of `icon_button`; the diff's panes are `virtual_list`'s (`list_keys`). The rows below come from
`c4::m9`'s page with a `Global` binding on 12 keys, each stop focused, then disabled, with a mutant each. The widget files'
own disabled tests for these (`widget_markdown`, `widget_code_editor`, `widget_diff_view`) bind no shortcut on the key, so none of
them fails under any of those mutants: they hold the walk and the reports, not the keys.

Re-run for M11 (`c4::m11`, `m9`'s typed form: one stop per reader on a page of its own, a `Global` binding on 12 keys, the dialog's
on `Scope::Overlay`): the three "Does not hold" readers (`stepper`, `slider`, `search_picker`'s trigger) and the two that took a
Control, Alt or Command chord (`tab_strip`, `star_rating`) now take their keys through `consume_plain_key`, `activation_keys` or the
slider's event filter, taking them whether or not they are enabled and acting only when enabled; a chord on them is a shortcut. All
five run a Command chord on each named key they take, enabled and disabled. Each of the five has a mutant (its reader put back as it
was) that fails the disabled test or the chord test or both, and `activation_keys` leaving a disabled key fails the readers' test
(the search picker's trigger and the tab strip) and the hosts' test (the dialog's two buttons first). The Probe rows became Test rows.

A new reader, or a change to one, gets its row here. **Test** means a named test fails when that reader is made to leak
(a mutant of it, run at 406f780). **Probe** means only the scratch probe showed it: nothing in the repo holds it.

Holds, for the keys listed:

| Reader | Keys | Evidence |
|---|---|---|
| `button`, `icon_button`, `toolbar_label` | Enter, Space | Test: `widget_button::a_disabled_widget_keeps_the_keys_it_handles_from_the_shortcuts` |
| `checkbox`, `toggle` | Space | Test: the same |
| `radio_group` | Space, arrows, Home, End | Test: the same |
| Hosts of `Ui::button` or `icon_button`: `dialog`'s confirm and cancel, `toolbar_action`, the filter bar's clear, the tab strip's new tab | Enter, Space | Test (M11): `c4::m11::a_disabled_host_of_a_button_takes_enter_and_space_and_fires_no_binding` (the dialog's two on `Scope::Overlay`: `widget_dialog`'s own test binds `Global`, which cannot fail there, review F19); mutant: `activation_keys` leaving a disabled key fails it |
| `star_rating` | Enter, Space, arrows, Home, End | Test (M11): `c4::m11::a_disabled_reader_takes_every_key_it_takes_enabled_and_fires_no_global_binding` (Enter, Space, the arrows, Home, End), and Command on them: `a_chord_on_the_keys_of_the_five_readers_is_a_shortcut_enabled_and_disabled`; mutant: the reader back on `consume_key` gated on `enabled` fails both |
| `nav_list`, so `sidebar` | Enter, Space, Up, Down, Home, End | Test: `widget_sidebar::a_focused_row_turned_disabled_keeps_its_keys_and_leaves_its_chords` (Enter, Space), `c4::m7::a_disabled_page_takes_every_key_a_focused_composite_takes_and_fires_no_global_binding` (the rest) |
| `icon_rail` | Enter, Space, Up, Down, Home, End | Test: `c4`, the same |
| `split_panes` | arrows, Home, End | Test: `c4`, the same, and `widget_split_panes::a_strip_that_was_focused_and_is_then_disabled_still_takes_its_keys_and_acts_on_none` |
| `tab_strip`, its own keys (see `scroll_area` for PageUp and PageDown) | Enter, Space, Left, Right, Home, End | Test: `widget_tab_strip::a_disabled_strip_activates_nothing_from_enter_or_space_and_still_does_after_enabling`, `a_disabled_strip_keeps_the_arrows_home_and_end_from_the_shortcuts` |
| `menu` | Enter, Space, Up, Down, Home, End | Test: `widget_menu::a_disabled_scope_takes_the_keys_picks_nothing_and_marks_every_node` |
| `flyout`, its rows (`menu_rows`) | Enter, Space, Up, Down, Home, End | Test: `widget_flyout::a_disabled_flyout_closes_on_escape_picks_nothing_and_marks_every_node` |
| `dropdown`, with and without `max_rows` | Enter, Up, Down | Test: `widget_dropdown::a_disabled_dropdown_takes_the_keys_picks_nothing_and_marks_every_node` |
| `tree_view` | Enter, Space, arrows, Home, End, PageUp, PageDown | Test: `widget_tree_view::a_disabled_tree_toggles_and_selects_nothing_takes_its_keys_and_passes_the_walk` |
| `toasts`, the action buttons | Enter, Space | Test (M11): `c4::m11::a_disabled_host_of_a_button_takes_enter_and_space_and_fires_no_binding` (the `toast action` stop); mutant: the same `activation_keys` one |
| `toasts`, Cancel and Dismiss (`icon_button`, the `button` row's reader) | Enter, Space | Test: `widget_toast::the_toast_is_called_in_a_disabled_scope_and_every_node_says_so` holds Cancel; Dismiss (M11): the c4 test above (the `toast dismiss` stop) |
| `settings_page`, the restart action | Enter, Space | Test (M11): the c4 test above (the `settings restart` stop, focused); `widget_settings_page::a_disabled_page_reports_nothing_and_leaves_the_keys_to_shortcuts` never focuses it |
| `Ui::empty_state`'s and `Ui::callout`'s actions, `Ui::toast_history`'s clear (`Ui::button`, `icon_button`) | Enter, Space | Test (M11): the c4 test above (the `empty state action`, `callout action` and `toast history clear` stops) |
| `stepper` | Up, Down | Test (M11): `c4::m11::a_disabled_reader_takes_every_key_it_takes_enabled_and_fires_no_global_binding`; mutant: back on `consume_key` gated on `enabled` fails it and the chord test. Chords: `a_chord_on_the_keys_of_the_five_readers_is_a_shortcut_enabled_and_disabled` |
| `slider` | arrows | Test (M11): the same two c4 tests; mutant: the event filter back on `enabled` with no chord check fails both |
| `search_picker`, the trigger (`activation_keys`) | Enter, Space | Test (M11): the same two c4 tests; mutant: back on `consume_key` gated on `enabled` fails both. An open picker closes when disabled and focus returns to the trigger one frame later, so the frame that disables it has nothing to hold the box's keys; that is the close, not a reader |
| `command_palette`, its own keys | Up, Down, Enter | Test: `widget_command_palette::a_disabled_palette_takes_its_keys_activates_nothing_and_passes_the_walk` (`Scope::Overlay`) |
| `combo` | Enter, Space, Down | Test (D160): `widget_combo::a_combo_focused_then_disabled_keeps_its_keys_from_the_shortcuts`; a chord on them stays a shortcut, enabled and disabled: `a_chord_on_the_combos_keys_is_a_shortcut_and_opens_nothing` |
| `virtual_list`, so the list frame the table runs on | Up, Down, Home, End, PageUp, PageDown; Command+C with a selection | Test (D160): `widget_virtual_list::a_list_focused_then_disabled_takes_its_keys_and_changes_nothing`, `command_c_on_a_list_focused_then_disabled_copies_nothing_and_fires_no_binding`; chords: `a_chord_on_the_lists_keys_stays_a_shortcut` |
| `scroll_area`, a focused child the keys passed (including one in a disabled scope) | PageUp, PageDown, Home, End, in an area that overflows. Hosts: the page body and the settings content | Test (D160): `widget_scroll_area::a_focused_child_that_is_disabled_keeps_the_page_keys_from_the_shortcuts_and_scrolls_nothing`, `a_disabled_focused_child_leaves_f5_and_the_page_key_chords_to_the_shortcuts`, `nested_areas_take_a_page_key_of_a_disabled_child_once` |
| `table`, the header (`activation_keys` and `rove_keys`) | Left, Right, Home, End, Enter, Space | Test (M8): `widget_table::a_header_focused_then_disabled_takes_its_keys_and_changes_nothing`, `c4::m8::a_disabled_page_takes_every_key_a_focused_composite_takes_and_fires_no_global_binding` (header stop); mutants: the Enter and Space reader gated before it consumes and `rove_keys` skipped when disabled (both fail the widget test), the readers made `consume_key` (fails the chord test), `activation_keys` leaving a disabled key (fails the c4 test). Chords: `a_chord_on_the_tables_keys_stays_a_shortcut` |
| `table`, the body, through `virtual_list` (the row above) | Up, Down, Home, End, PageUp, PageDown | Test (M8): `widget_table::a_body_focused_then_disabled_takes_its_keys_and_changes_nothing`, the same c4 test (body stop); mutant: `virtual_list` consuming only when enabled fails the c4 test (`table body: ArrowUp reached ...`) |
| `kanban_board`, the cards (one roving stop) | Up, Down, Left, Right, Home, End, each also with Shift, Enter, Space | Test (M8): `widget_kanban_board::a_focused_card_turned_disabled_keeps_its_keys_and_acts_on_none`, the same c4 test (card stop). The arrow loop's own gate is masked by the `rove_keys` that follows it, which takes the same keys, so the mutant gates both: it fails both tests. Chords: `a_chord_on_a_card_stays_a_shortcut_enabled_and_disabled` |
| `kanban_board`, the column area, PageUp and PageDown (`scroll_area`) | PageUp, PageDown | Test (M8): `widget_kanban_board::page_keys_scroll_a_column_and_die_disabled` |
| Hosts of `Ui::icon_button`: the board's add column, add card and column actions | Enter, Space | Test (M8): `c4::m8::the_boards_buttons_focused_then_disabled_keep_enter_and_space_from_the_shortcuts`; mutant: `activation_keys` leaving a disabled key fails it |
| `text_field`, and the filter bar's box (`begin_edit`, M9 D177) | Enter, Space, Backspace, Delete, Left, Right, Home, End, a typed character, Command+A, V, Z; Command+C, X with a selection | Test (M9): `widget_text_field::disabled_keys::a_text_field_focused_then_disabled_takes_its_keys_and_changes_nothing`, `a_filter_bar_focused_then_disabled_...`, `a_key_the_engine_declines_still_fires_its_binding`, `a_clipboard_answer_in_a_disabled_frame_does_not_insert`; mutants: `run_events` gated on `focused` again, and acting while disabled (both fail the three box tests). `TextEdit::takes` is `apply(..).consumed` for every command and state (`text_edit::takes_is_what_apply_consumes_for_every_command_and_state`, mutant: Enter always taken) |
| `text_area` (`begin_edit`) | those, and Up, Down, PageUp, PageDown | Test (M9): `widget_text_field::disabled_keys::a_text_area_focused_then_disabled_takes_its_keys_and_changes_nothing`, the same mutants |
| `command_palette`, its search box (a filter bar) | Space, Backspace, Delete, Left, Right, Home, End, a typed character, Command+A, V, Z; Command+C, X with a selection (Up, Down, Enter by the palette's own keys, above) | Test (M9): `widget_command_palette::a_search_box_focused_then_disabled_takes_its_keys_and_changes_nothing` (`Scope::Overlay`); mutant: `run_events` gated on `focused` fails it |
| `selectable_text`, so `kv_list` values and the flyout's routes (each run), positioned and elided | Enter, Left, Right, Home, End, Command+A; Command+C with a selection. Elided text (`spec` differs from `full`): Command+A, C | Test (M9): `widget_kv_list::a_value_focused_then_disabled_takes_its_keys_and_changes_nothing`, `select_all_on_an_elided_value_focused_then_disabled_selects_nothing`; mutants: the whole-selection loop gated on `focused`, Select all acting while disabled, the positioned selection cleared while disabled (each fails one of the two) |
| `code_editor` editable, and the code block's text (read-only), through `begin_edit_with` (`run_events`) | Editable: Up, Down, Left, Right, Home, End, PageUp, PageDown, Enter, Command+A (typed text arrives as `Text`). Read-only: Command+A (the arrows are free, D181; its Page keys and Home and End are the area's, the `scroll_area` row) | Test (M9): `c4::m9::a_disabled_page_takes_every_key_a_focused_composite_takes_and_fires_no_global_binding` (the editor and block-text stops); mutant: a disabled box not consuming what `takes` says it takes leaks `code block text: Command+A`, `editor: Command+A` and the editor's named keys |
| `markdown`, the links (`activation_keys`) | Enter, Space | Test (M9): the same c4 test (link stop); mutant: the reader gated on `enabled` leaks `markdown link` |
| `markdown`, the task boxes (`activation_keys`) | Space | Test (M9): the same (task stop); mutant: the reader gated on `enabled` leaks `markdown task box` |
| Hosts of `Ui::icon_button`: the copy buttons of the code block and of markdown's fenced code, the diff's hunk actions | Enter, Space | Test (M9): the same (copy and hunk stops); mutant: `activation_keys` leaving a disabled key leaks `code block copy`, `diff hunk action`, `markdown link` and `markdown task box` |
| `diff_view`, the unified pane and each split pane, through `virtual_list` | Up, Down, Home, End, PageUp, PageDown | Test (M9): the same (body, left and right stops); mutant: `virtual_list` consuming only when enabled leaks all three. Command+C with a selection is the `virtual_list` row above, run on a list, not on a diff pane |

Not a leak: Escape in a pointer drag (`consume_key_while_pressed`: the splitter, `drag_gesture`) fired nothing enabled
and fired its binding once the scope turned disabled mid-drag (probe, splitter and tab strip). From reading: `Ui::interact`
reports no press in a disabled scope, so the drag has ended and Escape has nothing to cancel, which `drag.rs` leaves to
the shortcuts by design. A drag inside an overlay (a dialog body) is a different case, fixed in M8 (D175): `Ui::begin` used to turn
Escape into the overlay's dismissal and never queue it, so the drag could not take it. The three readers of
`consume_key_while_pressed` (`drag_gesture`, `free_drag_gesture`, the splitter) now call `Ui::note_live_gesture` while they drag,
and the next frame's Escape is queued for them while they hold the capture at the key (D176); once the drag ends the next Escape
dismisses the overlay.

One item disabled in a live group holds too, by probe: a nav row, a rail button, a menu row, a `toolbar_action`, the
dialog's disabled confirm. A disabled radio option takes its keys, and the arrows move on to a live sibling.

Not checked, from reading only:

- `free_drag_gesture`: no library caller, not run.
- Keys outside the 27, such as Alt word moves in a text field and Control chords. D157 leaves chords to the shortcuts where it applies.
- A closure host (`dialog` body, `popover`, `panel`, `page`, `side_panel`, `form_field`, `setting_row`, and a table's cell closure) reads no key: what it
  hosts has the row of that widget. The bar chart, pie chart and lane graph row read no key at all.

### Draw order

Inside one layer, back to front (the contract in `scene.rs`): the acrylic shapes (the fixed `Base` layer only: above it
`Painter::acrylic` draws as `Painter::frost`, a premultiplied over-fill with noise among the under shapes, D258), the under shapes, the
path fills (their own list, `LayerGeometry::fills`, drawn with the stroke pipeline so the order is
explicit, D105), the custom items in record order, the images in record order (`Layer::images`), the
text, the over shapes and the strokes. `Scene::in_order` is the order of the layers, and the one list every renderer
walks: the seven fixed layers back to front (`Base`, `Page`, `Popup`, `Modal`, `Raised`, `Outside`, `Toast`), each followed by the
overlays on it in tag order, which is open order (D256). `scene.layers[id as usize]` is what was drawn on `id` outside
any overlay (`Painter::on`, a toast, a ghost dragged from outside one); `Scene::overlays` holds each overlay's own
`Layer`, keyed by fixed layer and tag, and `Scene::merged` folds a fixed layer and its overlays into one for tests.
Everything of an older overlay draws before anything of a newer one on its fixed layer, however their calls fell in
the frame, and an exit keeps its overlay's tag, so it draws under an overlay opened after it. A layer with
`BackdropRequest`s (`Layer::backdrops`) is a stop: everything drawn before it is blurred, its requests draw over that,
and the layer follows, so a glass surface blurs everything drawn before it, other glass included (a glass menu over
a dialog with a blurred scrim frosts the dialog; D257). A request replaces its region: `mix(sharp, blurred, coverage x
alpha)` by an erase and an add, so nothing sharp stays in a translucent window (D258). Every request stands. Requests of one layer share a blur per
distinct sigma, and each has its own uniforms. Up to the last stop, and at least to `Scene::floor` (the fixed layer
`SCENE_LAYERS`, 2), the frame renders into the offscreen scene; a request below the floor stops at the floor. A frame
with no request draws straight into the target in one pass: no offscreen scene, no blit, and the offscreen targets are not made until the first frame with a request and are freed by `FrameRenderer::release_offscreen` (D408). A frame with one stop runs the two passes and one blur it always ran. Consequences a widget author meets: text draws above every fill
of its layer (a label shows through a fill drawn "over" it on the same layer), and a rounded clip
(`push_clip_rounded`) cuts shapes, strokes, fills and images but gives text and custom items only its
bounding rect.

### Motion

`docs/motion.md` holds the vocabulary: five duration tokens, seven easings, 15 kinds. A widget row
names a `Motion` (kind, token, easing, Reduced rule); `MotionTokens::resolve` turns it into a
duration under the frame's tier (`Full` runs it, `Reduced` maps the token or fades without
transform, `Off` snaps, D69). `Token::Zero` is a row that never runs, in any tier. A retarget while
in flight keeps position and velocity (D68). `conformance` samples a motion at 60 Hz and checks
monotone steps, the exact end and that it finishes within its duration plus one frame.
A busy loop's frames tick at `motion::Cadence` (30 a second by default, D298); a transition is never held to it. `Repaint::paced` puts a run of `Now` frames on the grid of a display's rate (D299).

### `lune-ui-wgpu` (`crates/lune-ui-wgpu/src/`)

| Module (file) | Purpose | Key items |
|---|---|---|
| `gpu` (`gpu.rs`, `shader.wgsl`) | The GPU every target shares: device, queue, noise texture, per colour format and dither amplitude the pipelines and the glyph atlas (D333); headless-capable; since M11 it reports a lost device and the app rebuilds (D241) | `Gpu` (`is_lost`), `instance`, `Uploaded`, `Globals` |
| `frame` (`frame.rs`) | One target's renderer: the scene, blur, target pass sequence over a core `Scene`, walking `Scene::in_order`; the frame's stops are where a layer has requests | `FrameRenderer`, `FrameParams` |
| `images` (`images.rs`, `image.wgsl`) | The image pipeline and the picture store: premultiply on upload, nearest at an integer ratio without rotation, else linear; rotated text is a raster of the shaped text drawn through it (D105, D106) | `Gpu::register`, `Gpu::release` (the `ImageStore` impl) |
| `blur` (`blur.rs`, `blur.wgsl`) | Backdrop blur: a stop per layer with requests, a blur per distinct sigma at each, and a replace by an erase then an add (D257, D258); the kernel cap and the working size come from `FrameParams.blur` (D264) | `Blur` |
| `surface` (`surface.rs`) | A window's swapchain; no winit dependency; present mode, frame latency and depth are options (D299, D328): `SurfaceDepth` (`Eight`, `Ten`, `Float16`, `Unorm16`, `Auto`) resolves to a format from the surface's formats and colour spaces, the alpha mode and the display's depth (`display_bits`), always in the sRGB colour space, and `set_options` re-resolves it live (D329, D330) | `WindowSurface`, `Acquired`, `SurfaceOptions`, `SurfaceDepth` |
| `dump` (`dump.rs`) | Offscreen targets and GPU readback to PNG; no screen capture; reads the 8-bit formats, `Rgb10a2Unorm`, `Rgba16Unorm` and `Rgba16Float`, quantised to 8 bits or at full precision (D334) | `target`, `read_rgba`, `read_rgba_f32`, `write_png` |
| `custom` (`custom.rs`) | App-owned GPU drawing inside a painted layer (the hook for app-specific drawing, D8) | `CustomDraw`, `CustomFrame`, `CustomItem` |
| `text_cache` (`text_cache.rs`) | cosmic-text shaping behind the core's `TextSystem`, including the caret, hit, line and segment queries, which read one row list per shaped text (`unicode-segmentation`, D86; D112) | `TextCache` |
| `raster` (`raster.rs`, `raster/embolden.rs`) | The one glyph rasterizer: cosmic-text's image for `GlyphParams::OFF` and for colour glyphs, otherwise the outline filled again, dilated and re-centred (`swash`, D295; the growth is the private `embolden` module, a copy of swash's with the push direction as an argument, D303); an app's own glyph renderer calls it too | `GlyphRasterizer` |
| `glyph` (`glyph.rs`, `glyph/`; private) | glyphon 0.12.0's renderer (atlas, pipeline cache, viewport, text renderer, shader), vendored as is bar the changes in each file's header (MIT, D294); the atlas is keyed by `GlyphKey { CacheKey, GlyphParams }` and re-rasterizes through `GlyphRasterizer` (D296) | none public |
| `platform` (private; `platform/{windows,other}.rs`) | The Windows DX12 backend choice | `configure` |

Asset: `assets/acrylic-noise.png` (Avalonia's texture). Tests: `tests/text.rs` (text contract),
`tests/targets.rs` (two targets on one `Gpu`), `tests/images.rs` (the image contract on the `Gpu`),
`tests/primitives.rs` and `tests/text_field.rs` (pixel probes on real fonts), `tests/acrylic_fade.rs`, `tests/stacked_glass.rs` and `tests/overlay_order.rs` (the glass: replace, frost, stacked blur, the order of overlays), `tests/device_lost.rs` (a destroyed device reports lost and a rebuild draws) and `tests/custom_draw.rs` (the hook through `draw_with`).

### `lune-ui-winit` (`crates/lune-ui-winit/src/`)

| Module (file) | Purpose | Key items |
|---|---|---|
| `input` (`input.rs`) | winit events to `RawInput` (since M10 the file-drop events, stamped with the last pointer position because winit gives none; `Translator::access` queues an assistive action; `set_touch_enabled(true)` makes `WindowEvent::Touch` an `Event::Touch` at its logical position, off by default so an app that does not ask is as at 0.7.0, and turning it off while touches are down cancels each, D346; `Ui::input()` stays the raw input, so a consumer's own widget reading `ui.input().events` sees `Event::Touch`, not the synthesized pointer events, D344); `FrameOutput` onto a window, its change detection the pure `OutputState::plan_output`; `keymap()` answers `Keymap::MAC` on macOS and `Keymap::PC` elsewhere (D211, D212) | `Translator`, `OutputState`, `OutputPlan`, `cursor_icon`, `keymap` |
| `clipboard` (`clipboard.rs`, `platform/clipboard_{os,none,web}.rs`) | The OS text clipboard (D213): one `Clipboard` per app, opened on first use, behind a crate-private backend trait; `service` runs a frame's requests in order. A paste over `MAX_PASTE_BYTES` (32 MiB) is refused whole, a write over it dropped, a failed write silent. In a browser (D428) the source is the page's asynchronous `navigator.clipboard`: each read opens a slot in an ordered queue and one reply per read is delivered in request order whatever order the promises settle in; a reply that settles after `service` returned is queued by the next `service`, and `with_wake` wakes the app for it | `Clipboard`, `Clipboard::with_wake`, `MAX_PASTE_BYTES` |
| `window` (`window.rs`) | Glass, popover and panel window attributes (a borderless, transparent, fixed-size, shadowless window, D312), `ResizeEdge` to winit's direction | `glass_attributes`, `popover_attributes`, `panel_attributes`, `resize_direction` |
| `access` (`access.rs`; feature `accesskit`) | The semantic tree out to AccessKit and its actions back. AccessKit calls the handlers on its own thread: they touch only `Shared` (a flag, a queue capped at 256, the app's `wake`), and the frame reads it on the app's thread. No lock is held across `wake`. | `AccessBridge`, `tree_update`, `action_from`, `NodeCache`, `RootInfo`, `BridgeError` |
| `platform` (private; `platform/{macos,windows,other}.rs`) | Per-platform window attributes and the keymap (the compile-time one: `Keymap::PC` on a wasm build, so a web app asks `lune_ui_platform::web::keymap()`, D430) | `glass`, `popover`, `panel`, `keymap` |

Tests: `tests/input.rs` (translator against `ScriptedInput`, key, button, cursor and edge mappings, the file-drop events); `tests/clipboard.rs` (on a fake backend; one `#[ignore]`d `real_round_trip` on macOS, run by hand);
`tests/access.rs` (the bridge with no window, each update replayed into `accesskit_consumer`, run
only with the feature; the gate runs the crate both ways).

### `lune-ui-platform` (`crates/lune-ui-platform/src/`)

| Module (file) | Purpose | Key items |
|---|---|---|
| `material` (`material.rs`, `material/{macos,windows,other}.rs`) | OS backdrop per platform; the adapters map the `OsMaterial` descriptor (`macos.rs` `effect_of`, `state_of`; `windows.rs`), D285 | `apply`, `apply_rounded`, `WindowBackdrop`, `Material` and the descriptor types (re-exports) |
| `tray` (`tray.rs`) | The tray item: image, tooltip, title (`set_title`, `shows_title`: the status item's own title on macOS, the tooltip's first line on Windows, D439), rect, clicks; `Unsupported` where there is no tray (D222) | `Tray`, `TrayImage`, `TrayRect`, `TrayButton`, `TrayEvent`, `TrayError`, `set_event_handler` |
| `popover` (`popover.rs`) | The guard of a tray surface's window (D223, D224) | `PopoverWindow`, `frontmost_app` |
| `desktop` (`desktop.rs`, `platform/desktop.rs` and `platform/desktop/`) | The desktop as the OS reports it, in the core's desktop units (D313): the monitors and work areas, the pointer, a window's frame, one batch move of several windows, the window under a point, and the bits per channel of a window's display (`display_depth`, D331: macOS reads the screen and its extended-range headroom; Windows and Linux return `None`). `set_window_shape` gives a window its shape (D315): a window region on Windows, a `ShapeFollower` that toggles whether the window takes clicks from the polled pointer on macOS, nothing elsewhere. These read live OS state, which is an adapter's job (like `frontmost_app`); the core stays pure and the app passes the values in | `monitors`, `pointer`, `window_frame`, `set_window_origin`, `move_windows`, `window_at`, `units_per_logical`, `display_depth`, `set_window_shape`, `ShapeMode`, `ShapeFollower`, `Follow` |
| `group` (`group.rs`, `platform/group.rs` and `platform/group/`) | A leader and its members that the OS treats as one (D316): owned windows on Windows (one taskbar button; raise, on top and minimise as one), child windows for the docked members on macOS; `owned_by` also serves a popup. A member is never minimised alone | `WindowGroup`, `owned_by` |
| `mobile` (`mobile.rs`, `platform/mobile.rs` and `platform/mobile/{ios,other}.rs`) | What a phone app needs from the OS (D354): `attach_to_scene` puts winit's `UIWindow` in the app's `UIWindowScene` (the attach, or one process-wide observer for a scene that connects later) and re-seats its root view controller, so the app runs under the UIScene life cycle iOS 27 requires; the app's `Info.plist` declares the scene manifest (`docs/mobile.md`). The iOS half uses `objc2-ui-kit` 0.3 (D353); every other OS gets the inert twin (`NotNeeded`), so every item exists on every target. `safe_area` (D355) derives the safe-area insets in logical pixels from winit's four position and size queries on iOS (`inner_*` is the safe area, `outer_*` the screen) and is `Insets::ZERO` off iOS and Android (Android: `platform/mobile/android.rs`, below); the app pushes it as `Event::SafeArea` after `Translator::take` each frame. The life cycle stays winit's `suspended` and `resumed` (D356), and the app's order is: stop frames on `suspended`; keep the `WindowSurface` on iOS (its layer survives the background) and drop it only where the OS destroys it (Android, M8), rebuilding against the same `Gpu`; clear the stop and redraw on `resumed`; request every frame from `about_to_wait`, never inside `RedrawRequested` (a request made there is lost while iOS is idle), and turn `StartCause::ResumeTimeReached` into a frame (the wake-up of a `Repaint::At`; `apps/demo` is the example, `docs/mobile.md`). `KeyboardInset` (D357) observes UIKit's keyboard-frame notifications and keeps the bottom overlap of the keyboard's end frame with the window's view (logical points, `!Send`); its `on_change` only wakes the app, and the app pushes `Event::KeyboardInset(inset())` after `take` and lays out above `Ui::keyboard_inset()`; inert (zero) off iOS and Android, where Android's inset is the content rect's bottom split against a baseline (D8, `platform/mobile/android.rs`). `Pasteboard` (D358) is the phone's `UIPasteboard` as a `ClipboardBackend` (the trait moved to `lune_ui_core::input`, with a re-export at `clipboard::Backend`): an iOS app builds `Clipboard::with_backend(Box::new(Pasteboard::new()))`; `UIPasteboard`'s text calls are `unsafe` and `lune-ui-winit` forbids it; main thread only (`Err` elsewhere), `Err` off iOS and Android, and the 32 MiB cap stays in `Clipboard::service`. On Android (`platform/mobile/android.rs`, D422) `Pasteboard` is `ClipboardManager` through JNI (`jni` 0.22, the VM and the Application from `ndk-context` 0.1; `unsafe` only in that file, two blocks with `SAFETY` comments, D9), and the Android half of `safe_area` (D7) and `KeyboardInset` (D8) reads the content rect. The Android module is compiled only for `target_os = "android"` | `attach_to_scene`, `SceneAttach`, `safe_area`, `KeyboardInset`, `Pasteboard` |
| `web` (`web.rs`, `platform/web.rs` and `platform/web/{keys,wasm,other}.rs`) | What a page needs for the canvas (D429, D430): `TextInput` owns one hidden `<textarea>` (`data-luneui="text-input"`) that takes the DOM focus while the toolkit edits text, mirrors winit's `set_ime_allowed` and `set_ime_cursor_area` (`set_allowed`, `set_area`) and yields `winit::event::Ime` values for `Translator::ime` (a printable key reaches a field once, through the textarea's `input` event; named keys and Ctrl or Cmd chords are re-dispatched on the canvas; the pure routing, composition and focus rules are `keys.rs`, compiled for wasm and the tests); `passes` and `take_focus` keep the canvas-to-textarea hand-over from reaching the toolkit as a lost focus; `keymap()` answers `Keymap::MAC` or `Keymap::PC` from the platform name the browser reports. Every item exists on every target; off the web `TextInput` is inert (`take` empty, every event passes) and `keymap()` is the compile-time choice, as `mobile` is off the phones. In a browser the other modules degrade through their `other.rs` twins: `PopoverWindow::wrap` is an `Err` (D430), the tray is `Unsupported`, the material is `Opaque`, window shape is `Unsupported`, groups and docking record only (`docs/web.md`). wasm-only dependencies: `wasm-bindgen` and `web-sys`; no `unsafe` | `TextInput`, `keymap` |
| `platform` (private; `platform.rs`, `platform/{item,macos,windows,other}.rs`) | The OS half of both: `item.rs` is the `tray-icon` wrapper macOS and Windows share, `macos.rs` the panel class swap. With `material/macos.rs`, the only `unsafe` | `Panel`, `TrayItem` |

Tests: unit tests in `tray.rs` (image sizes, an unplaced rect), `platform/item.rs` (the click rule), `desktop.rs` (the shape's region points, the follower's decision, the macOS flip and rounding), `group.rs` (what macOS orders on a raise and a minimise: pure helpers that run on every host) and `platform/other.rs` (`Unsupported`, so they run in the Linux half of `scripts/check-targets.sh`). Nothing in the gate opens a window or a status item; `gallery --smoke-panels` does, by hand.

### `lune-ui` (facade, `crates/lune-ui/src/lib.rs`)

One `pub use` per module keeps every `lune_ui::<module>` path. Six modules merge a core and an
adapter part: `text` (core text plus `TextCache`), `window` (core window helpers plus the winit
attributes), `input` (core model plus the winit translation), `access` (core model plus, with the
facade's `accesskit` feature, the bridge), `tray` (core raster, placement and click rules plus the OS item), `desktop` (core units, monitors, popup placement and shapes plus the OS reads, moves and shaping). The facade also re-exports `dock`, `group`, `testing`, `json`, `clipboard` and `popover`.
Boundary rule 11 keeps it free of items.

## Seams

Each seam is a core model (data or trait) that adapters implement, a fake in `lune_ui_core::testing`
and a contract test the real adapter passes too (R-nfr-8).

| Seam | Core model | Adapter | Fake | Contract test |
|---|---|---|---|---|
| Display list (renderer) | `scene::Scene` data and its draw-order contract (a draw layer per overlay, a blur per glass request; D256, D257); no renderer trait (D25) | `lune-ui-wgpu`: `Gpu::upload`, `FrameRenderer::draw` | `RecordingRenderer` | `records_the_documented_draw_order` (`testing/recording.rs`); two-target pixel equality in `lune-ui-wgpu/tests/targets.rs`; `tests/overlay_order.rs` and `tests/stacked_glass.rs` (the order of overlays and the stacked blur, on the GPU) |
| Text shaping | `text::TextSystem` (`prepare(spec, scale)`, `measure`, `caret`, `hit`, `lines`, `segments`) | `lune-ui-wgpu`: `TextCache` over cosmic-text; the glyphs are rasterized by `GlyphRasterizer` from the frame's `text::TextRendering` (D295, D296) | `FakeText` | `text_system_contract`, run in `lune-ui-wgpu/tests/text.rs` and on the fake |
| Pictures | `image::ImageStore` (`register`, `release`); the app decodes | `lune-ui-wgpu`: `Gpu` | `FakeImages` | `image_store_contract` (`testing/images.rs`), run on the fake and in `lune-ui-wgpu/tests/images.rs` |
| Input and output | `input::{RawInput, FrameOutput}` | `lune-ui-winit`: `Translator`, `OutputState` | `ScriptedInput` | `lune-ui-winit/tests/input.rs` (translator and scripted input agree) |
| OS glass | `backdrop::Backdrop` (`best_supported`, `apply`) | `lune-ui-platform`: `WindowBackdrop` over `apply` | `NullMaterial` | `backdrop_contract`, run on `NullMaterial`; OS glass is not run headless |
| Windowing | the core's window helpers and `FrameOutput::commands`; the app owns the event loop | `lune-ui-winit` | `ScriptedInput` | as input |
| Clipboard (M10) | `input::ClipboardRequest` in `FrameOutput`, and `Event::ClipboardText` or `ClipboardUnavailable` back (D213) | `lune-ui-winit`: `Clipboard::service` over `arboard` | `ScriptedInput::clipboard_text`, `clipboard_unavailable`; a fake backend in the adapter's tests | `lune-ui-winit/tests/clipboard.rs` (the gate never touches the OS clipboard; one `#[ignore]`d `real_round_trip`, run by hand) |
| Accessibility (M10) | `access::{SemanticTree, Node, AccessAction}` filled by the `Ui` (D46) | `lune-ui-winit`, feature `accesskit`: `AccessBridge`, `tree_update`, `action_from` (D216, D217) | `ScriptedInput::access` for the actions; the tree is plain data | `lune-ui-winit/tests/access.rs`: each update replayed into `accesskit_consumer`; the crate is built and tested with and without the feature |
| Tray (M10) | `tray::{icon_bitmap, bar_from_tray, place_surface, TrayToggle}`, pure (D218 to D221) | `lune-ui-platform`: `Tray` over `tray-icon`, `PopoverWindow` (D222 to D224); `Unsupported` on Linux | none: the core half takes rects and times in and bitmaps and actions out, so it needs none | `lune-ui-core/tests/tray.rs`; the adapter's unit tests; `gallery --smoke-platform` by hand (a logged-in GUI session) |

Desktop (0.6.0, D309 to D318) is a seam with no fake: the pure half is in the core (`desktop`, `dock`: units, popup placement, shapes, docked sets, snapping and the group drag), the adapter is `lune-ui-platform` (`desktop`, `group`), and the app passes what the adapter reads into the core's functions. `desktop::pointer()` and `desktop::window_at()` read live OS state inside library `src` as an adapter exception, like `frontmost_app`: boundary rule 4 (clock and environment) does not cover them, and the core stays pure. The core's tests (`tests/desktop.rs`, `tests/dock.rs`) prove the maths; the adapter's pure helpers run on every host; what only a real desktop shows is checked by `cargo run -p gallery -- --smoke-panels`, by hand in a logged-in GUI session (Windows only so far).

## Dependencies

Locked versions (`Cargo.lock`; the M1 set was identical to Luneterm 296cfdc's, and M10 adds to it,
so the lock parity check of `scripts/pixel-gate-luneterm.sh --parity-only` fails by design from M10 on;
DECISIONS D15 to D23, D38, D213, D216 and D222 record each). Each crate's allowed set is enforced by boundary rule 9.

| Crate | Version | Used by | For |
|---|---|---|---|
| `lune-ui-core` | path | every other crate | none: it declares no dependency |
| `winit` | 0.30.13 | lune-ui-winit, lune-ui-platform, gallery | windowing |
| `wgpu` | 30.0.1 | lune-ui-wgpu, gallery | GPU renderer |
| `cosmic-text` | 0.19.0 | lune-ui-wgpu | text shaping |
| `swash` | 0.2.10 (default features; already in the lock through cosmic-text) | lune-ui-wgpu | the outline fill of `GlyphRasterizer` (D295) |
| `etagere`, `lru`, `rustc-hash` | 0.3.0, 0.16.4 (`default-features = false`), 2.1.3 | lune-ui-wgpu | the vendored glyph atlas (D294) |
| `bytemuck` | 1.25.2 | lune-ui-wgpu | casting vertex data |
| `png` | 0.18.1 | lune-ui-wgpu, dump-compare | frame dumps, compare |
| `window-vibrancy` | 0.8.1 (macOS, Windows) | lune-ui-platform | OS glass |
| `objc2`, `objc2-app-kit` | 0.6.5, 0.3.2 (macOS; features `NSScreen`, `NSEvent` and `NSGraphics` added in 0.6.0, D314) | lune-ui-platform | NSView access for glass, the panel class, the status item's appearance (D222, D223); the screens, the pointer, the window at a point and child windows (D313 to D316) |
| `windows-sys` | 0.61 (Windows; features `Win32_Foundation`, `Win32_Graphics_Gdi`, `Win32_UI_WindowsAndMessaging`; already in the lock through window-vibrancy, tray-icon and arboard, so no package is added) | lune-ui-platform | window regions, the cursor position, a batch window move, the window at a point (D314) |
| `raw-window-handle` | 0.6.2 (macOS) | lune-ui-platform | native window handle |
| `jni` | 0.22 (Android only, under `[target.'cfg(target_os = "android")'.dependencies]`; already in the lock through android-activity) | lune-ui-platform | `ClipboardManager` through JNI (D422) |
| `ndk-context` | 0.1 (Android only; already in the lock through android-activity) | lune-ui-platform | the Java VM and Application for JNI (D422) |
| `tray-icon` | 0.24.2 (`default-features = false`, macOS and Windows; pulls `muda` 0.19.3, unused) | lune-ui-platform | the OS tray item (D222) |
| `pollster` | 0.4.0 | gallery; lune-ui-wgpu (dev) | block on async `Gpu::new` |
| `arboard` | 3.7.0 (`default-features = false`; pulls `clipboard-win` 5.4.3 and `error-code` 3.4.0 on Windows) | lune-ui-winit | the OS text clipboard (D213) |
| `accesskit`, `accesskit_winit` | 0.25.0, 0.34.0 (optional, feature `accesskit`; `accesskit_unix` brings `zbus` and an async stack on Linux) | lune-ui-winit | the OS accessibility API (D216) |
| `accesskit_consumer` | 0.39.0 | lune-ui-winit (dev) | the tests' check that AccessKit accepts each update (D216) |

`window-vibrancy` also pulls `objc2` 0.5.3 and `objc2-app-kit` 0.2.2 beside `objc2` 0.6.5 and
`objc2-app-kit` 0.3.2. The facade `lune-ui` depends on the four crates only. Bundled assets and their
licences: `THIRD_PARTY_NOTICES.md`.

## Multi-window model

One `Gpu` and one `TextCache` serve the whole app; each window adds its own state:

- per app: `Gpu` (device, queue, noise texture, per-format pipelines and glyph atlas) and `TextCache`
  (text scale is a per-call argument, so windows at different scales keep their entries side by
  side instead of re-shaping everything on each scale change, D27); the text-rendering setting is
  not state but a frame value, `FrameParams.text`, so each window may pass its own and the atlas keeps
  glyphs of several settings side by side (D296);
- per window: a `WindowSurface` (swapchain), a `FrameRenderer` (everything a draw writes: globals,
  viewport, text renderers, blur textures, so two targets never share a write that lands at the next
  submit, D28), a `Painter` building a `Scene` and its hit list each frame, a `Translator`
  (`RawInput` in) and an `OutputState` (`FrameOutput` out);
- per headless target: a `FrameRenderer` and an offscreen texture from `dump::target`; no window;
- the tray's surface (M10, D225): a second window on the same `Gpu` and `TextCache`, with its own `WindowSurface`, `FrameRenderer`, `UiStore`, `Translator`, `OutputState` and (macOS) the `PopoverWindow` guard. The app creates it once and reuses it: a click on the tray item goes through `TrayToggle` and `place_surface`, the surface draws `Ui::flyout_window` or `Ui::menu_window` with the window as the rect, and the app hides the window once the response says dismissed and the frame is idle. The guard drops before the window handle, and the host drops before the event loop returns (`gallery`'s `popover.rs` is the worked example).
- docked panels (0.6.0, D313 to D317): several long-lived panel windows on the same `Gpu` and `TextCache`, each with the per-window state above. The first is the leader of a `WindowGroup` and the others are its members (owned windows on Windows, child windows for the docked ones on macOS), so they raise, stay on top and minimise as one. Each has a `WindowShape` (a window region on Windows, a pointer follower on macOS) that the app sets again after `Resized` and `ScaleFactorChanged`, so the desktop shows, and takes clicks, between the parts. A drag is the app's: it reads `desktop::pointer()` on every pointer event, runs a `DockDrag` over the windows' frames and moves the set with `desktop::move_windows`. A menu is a window of its own, owned by the panel that opened it and placed by `desktop::place_popup`. The gallery's `PanelsHost` (`apps/gallery/src/panels.rs`) is the worked example.

Call `Gpu::end_frame` once per app frame, after every window drew; calling it per window only ages
text entries faster. `acquire` returns `Acquired::Redraw` instead of asking a window to redraw, and
the app calls `pre_present_notify` before `WindowSurface::present` (D29). Window-mode code (surfaces,
present, output commands, OS glass) is compile- and review-checked in M2; no gate opens a visible
window.

## Extension points

| Point | Mechanism |
|---|---|
| OS glass | A new `material` submodule (`crates/lune-ui-platform/src/material/`) behind `Backdrop` and `apply` |
| Another renderer | Consume `Scene` in the documented draw order; test the painter side with `RecordingRenderer` |
| Another text shaper | Implement `TextSystem`; pass `text_system_contract` |
| Another windowing library | Translate its events into `RawInput`, apply `FrameOutput`; script it with `ScriptedInput` |
| Widget | A file under `crates/lune-ui-core/src/widgets/`: a public `Look` with `of(theme, state)`, a `paint` function, the Painter-API function as a wrapper, a `Ui` method that interacts, animates through `Motion` rows and emits its node; a catalogue file; a gallery page; a `tests/widget_<name>.rs` with the rest-identity test (settled `Scene` equals the Painter function's) |
| Overlay | `Ui::overlay` with `OverlayOptions` (layer, modal, dismissal, anchor, initial focus, open and close `Motion`) and an exit painter; `Ui::menu` and `Ui::dialog` are the worked examples |
| Gallery page | A file under `apps/gallery/src/pages/` implementing `PageState`, its `UiScene`s (timed scripted input, then a capture frame, with the `Repaint` it must report) and one line in `apps/gallery/src/pages/mod.rs` |
| Test locale | A `StringTable` returned by `PageState::strings` (the gallery's `locale` page wraps every default in brackets) |
| Look | A `Theme` value handed to the `Painter`; `theme::DARK` and `lunegit_dark` are one; a theme file loads over a base with `Theme::from_json` (the app swaps by passing the new theme: the swap frame snaps every colour, D209) |
| Locale file | `Catalog::from_json`, then `StringTable::overlay` onto the table the app returns from `PageState::strings`; `audit_template` checks a template |
| Tray surface | `Ui::flyout_window` or `Ui::menu_window` in a window of its own, placed by `tray::place_surface`, opened and closed by `TrayToggle`; the macOS window is wrapped in `PopoverWindow` |
| Docked panels | Borderless windows from `panel_attributes`, members built with `WindowGroup::member_attributes` and added to a `WindowGroup`; a `WindowShape` through `desktop::set_window_shape` (set again after a resize); a drag by `DockDrag` over `desktop::window_frame`s with `desktop::move_windows`; a menu in its own window by `popover_attributes` plus `owned_by` and `desktop::place_popup`; `apps/gallery/src/panels.rs` is the worked example |
| App-specific drawing | `CustomDraw`, one implementation per slot passed to `FrameRenderer::draw_with`; the gallery's `apps/gallery/src/custom.rs` is the worked example. The terminal-grid renderer built on it stays in Luneterm (D8) |
| Fonts | The app passes font bytes and family names to `TextCache::new_static` for bundled `include_bytes!` fonts (no copy; `with_locale_static` adds a locale) or `TextCache::new` (or `with_locale`) for bytes read at run time (copied); the library bundles none and loads no system font (D5, D12, D78, D409) |

## Gallery pages and bench

`apps/gallery` is app code (it reads the clock for the bench and bundles fonts). Every screen is a
`Page` in `apps/gallery/src/pages/mod.rs`: the legacy pages (`reference`, `effects`) hold the 14 fixed Painter-API
scenes the pixel gate compares and keep their drawing code; every other page draws through the `Ui`
(D73). A Ui page has a live state (window mode, the bench), scripted `UiScene`s (timed input, then a
capture frame, with the `Repaint` it must report: `Settled` or `Moving`) and optional bench steps.
`-states` scenes are specimen sheets painted through the widgets' public `Look` and `paint`
functions; mid-transition and interaction scenes are live scripted `Ui` frames. Pages: `button`,
`toggle`, `checkbox`, `label`, `stepper`, `combo`, `text_field`, `dialog`, `dropdown`, `menu`, `motion`,
`ui`, `focus`, `a11y`, `locale`, and from M5 `stack`, `image`, `shortcuts`, `primitives`, `scroll_area`,
`scrollbar`, `virtual_list`, `popover`, `tooltip`, `text_edit`, `ime` and `drag_drop`, and from M6 `badge`, `status_dot`,
`verdict_row`, `progress`, `spinner`, `callout`, `stat`, `kv_list`, `row`, `list_row`, `form_field`, `steps`,
`nav_item`, `radio_group`, `star_rating`, `slider`, `filter_bar`, `search_picker`, `tab_strip`, `toolbar` and `banner`, and from M7
`flyout`, `toast-notifications`, `command-palette`, `page`, `panel`, `sidebar`, `side-panel`, `icon-rail`, `split-panes`,
`tree-view` and `settings-page`, from M8 `table`, `bar-chart`, `pie-chart`, `kanban-board` and `lane-graph`, and from M9 `code-block`,
`code-editor-view`, `markdown-preview` and `diff-view`, from M10 `theme`, `tray` and `file-drop`, from M11 `window`, and from mobile M3 `touch`, M5 `touch-widgets` and M6 the seven `Mobile` pages
(100 pages in all, the showcase's nine labs and its shell page among them, 527 scene names, one of them at scale 1.5, `ui-controls@1.5x`, D243; every page of the same pattern: a live state, scripted scenes, a bench timeline).
The `touch` page lays out for a phone and honours `Ui::safe_area`; its ten `phone-touch-*` scenes run in `page::PHONE`, a 402 by 874 logical window (the iPhone 16 Pro simulator's, 62 pt above and 34 pt below for the bars) at scale 3, chosen by the `phone-` prefix of the scene id (`UiScene::window`), with the safe area told by `Ev::SafeArea` and the finger by `Ev::TouchStart`, `TouchMove`, `TouchEnd`, `TouchCancel` and `TouchOn` (D351); the `touch-widgets` page (mobile M5, D366) is the same kind of phone page after `touch`, with eleven `phone-widgets-*` scenes in `page::PHONE`, the existing widgets under a finger and the app's edit menu on `Ui::edit_actions` and `Ui::edit_command` (D364); the seven mobile M6 pages (`bottom-sheet`, `nav-bar`, `tab-bar`, `nav-stack`, `pager`, `swipe-actions`, `pull-to-refresh`) are phone pages in the `Mobile` sidebar group after Labs, with 28 `phone-*` scenes in `page::PHONE` (D370 to D375); `apps/gallery/src/pages/controls_ui.rs` is the shared composition of every M4 widget that the
core pages draw. Window mode builds a `Ui` per frame over the page's live state; dump and bench
drive the same state through a `Player` (a scripted input, the retained store and the page state). A scene's `Expect` is `Settled` (`Idle`),
`Moving` (`Now`) or, for a pending tooltip, `Waiting` (`At`). `Ev` scripts pointer, scroll, typed text, keys
with modifiers, IME preedit and commit, the clipboard's answer, file hover and drop, and a cue (a script's way to ask for what a pointer would, as the theme swap does); the window answers a clipboard
request from the OS clipboard (D215; `--dump` never builds one). `UiScene.scale` is an `f32`. A page may also name a theme and a tray state (`PageState::theme`, `tray_state`), read by the `Player` and by window mode. `gallery --smoke-platform` (a logged-in GUI session; exit 2 without one) puts a real item in the tray for about 2 seconds and prints each fact it measured (D225). The bundled fonts have no CJK glyph, so the IME scenes'
"かな" draws as boxes (D90). A shown overlay fades from the first frame that draws it, so a scene that wants
it visible needs a frame at the due time. Window mode and the bench draw the list page with 1,000,000 rows, the code editor page with a 1,000,000-line document, the table, lane graph and diff pages with 100,000 rows or lines, and the markdown page with a document of 2,800 blocks (400 sections).

### The showcase

Window mode opens one page, the showcase (`apps/gallery/src/showcase/`, D246 to D254), which hosts every other page. `Showcase` is an ordinary Ui page:
`mod.rs` draws three panes (the sidebar with its search field, the content pane, the settings pane) and holds the hosted page as a child `Box<dyn PageState>`
under an id scope of its own; a chosen scene's script is replayed into the frame's input through `PageState::inject`. The hosted page draws on a `Stage`
(`Stage::at(rect)`: its card at the rect, no window glass, the host's clip kept by the painter's own clip stack) on a fixed 1,020 x 616 canvas that scrolls in the pane.
`nav.rs` is the sidebar model (groups, rows, search, row keys). `settings.rs` is the global settings, answered to the window through the `PageState` hooks
`theme`, `tier`, `frame_params`, `material`, `time_scale` and `zoom` (the window keeps an accumulated clock, so a speed change never jumps time, and scales the
pointer with the zoom). `knobs.rs` is `Knobs` (`toggle`, `choice`, `number`, `text`, `button`), the rows a page declares in `PageState::knobs`. `labs/` holds the
glass, blur, effects, motion, tokens, clipboard and JSON pages, each an ordinary page in `PAGES`. A page that changes layers inside the pane keeps the pane's clip
(`Painter::on` changes only the layer, D265). Tests: `showcase::tests` (clicks through `Translator`, the settings, the clip),
`showcase::knobs::tests` (one turned knob per page, and every sidebar page has a knob or a named reason not to).

`gallery --bench [--runs N] [--frames N] [--size WxH]` times offscreen frames: a timeline per page,
cost probes (text fades, a scaling and fading dialog over a blurred stripe page) and a 4 ms-sleep
self-test that calibrates the instrument. Warm-up 3 frames, 5 runs by default, at 2080 x 1320
(1040 x 660 at 2x). Each run is judged on its own: p99 at most 16.6 ms and no frame over 33 ms; a
page is `OVER` only when at least half its runs are, and a minority of over runs is printed beside
its `ok`. The self-test's spread (p99 and worst above its p50) and the load average are printed with
every verdict; nothing refuses a busy machine (D85). It is the milestone acceptance run, not part of
the per-commit gate.

The catalogue is checked by `apps/gallery/src/catalogue.rs` (unit tests, in the gate; no dependency): every scene an
entry claims is a scene or page of the gallery and every gallery scene is claimed; a non-external entry names a scene or says
`n/a —`; a `done` entry has no owner, a `source:` that exists, no open "still needs" and a `- Done (D47, M11):` line whose cited
tests exist (D236); every requirement id is cited or listed; every motion kind and easing is named where its scene is claimed;
and the `in-progress` entries are exactly the two Class B ones (D234). Each check is shown to fire on a wrong inline entry.

## Boundary rules

`scripts/check-boundaries.sh` runs these (output `rule N: <path>:<line>: <text>`; exit 1 on an
offender, 2 when a scanned path or a tool is missing):

| Rule | Checks | Backs |
|---|---|---|
| 1 | No `crates/*/Cargo.toml` names an app | hard rule 1 |
| 2, 3 | No file under `crates/` names luneterm, or app or terminal words (exceptions: `scripts/boundaries.allow`) | hard rule 1 |
| 4 | No `crates/*/src` file reads the clock or the environment | hard rule 2 |
| 5 | Every manifest inherits the workspace licence | hard rule 7 |
| 6 | `unsafe` only under `lune-ui-platform/src/platform/` or `src/material/`; every other crate's `lib.rs` has `#![forbid(unsafe_code)]` | hard rule 3 |
| 7 | `lune-ui-core` declares no dependency of any kind (as `cargo metadata --no-deps` reports them) | crate rule |
| 8 | No third-party crate path or `extern crate` in a file under `lune-ui-core` | crate rule |
| 9 | Every crate dir is registered with its allowed dependency names and is the workspace member of that name; every dependency cargo reports is within its lists; a name on a crate's optional list (`accesskit`, `accesskit_winit`) only as a normal, optional dependency; an unregistered dir, a rename, a path dependency outside `crates/<name>`, or a root `package =`, `[patch]` or `[replace]` fails; adapters name no `lune-ui-*` crate but the core | crate rule (adapters depend on the core only) |
| 10 | No OS predicate in `cfg` outside `platform/` or `material/` dirs, except `#[cfg]` on `mod x;` or `use`; a wrapped statement is joined (strings and comments skipped), one open after 40 lines fails | hard rule 3 |
| 11 | `crates/lune-ui/src` holds only `lib.rs`, with no item definitions | crate rule (facade only) |
| 12 | Compiled code comes only from the scanned files: build targets are `src/lib.rs` and its modules (`tests/` files are not library code and are not scanned); no `path = "..."` attribute or `include!` in `crates/*/src` (comment lines and `let path =` bindings are not attributes) | rules 6, 10, 11 (what they scan is what is built) |

The script does not cover hard rules 4 (a new dependency needs a DECISIONS row; rule 9 forces a
script edit but does not check the row), 5, 6 (licence rows), 8, 9 or 10 (`gen-component-index.sh
--check` covers 10). Hard rule 3 reads: platform code lives in the adapter crate that implements the
seam, in `platform/` or `material/` files, so the Windows DX12 choice is in
`lune-ui-wgpu/src/platform/`, the winit attributes in `lune-ui-winit/src/platform/` and the glass in
`lune-ui-platform/src/material/` (D32).

## Known deviations

The two M1 deviations are resolved: the inline `cfg(target_os)` in `gpu.rs` and `window.rs` moved
into `platform/` files (step 8), and `Gpu::new` takes an optional compatible surface, so a headless
device needs no window (steps 3 and 4). The limits that remain are choices with a row or an entry,
not missing parts (D237, D245): text cannot be cut by a rounded clip (it gets the bounding rect) and draws above the
fills of its layer, so overlapping labels show through during a drag; the bundled fonts have no bold,
CJK or italic face; the API gaps marked in the entries. `docs/STATE.md`, "Carried limits", lists them with
the milestone limits. What nothing here verifies is real typing with an input method, bidi caret
placement, a screen reader, and the Windows and Linux run time (`docs/STATE.md`, "Unverified here").

## API changes since M1

The migration map for Luneterm is built (`docs/consuming.md`, "Migration map"; Luneterm's `lune-termview`
uses `color`, `custom`, `paint`, `dump`, and the facade keeps those paths, so it checks against the
snapshot with no source change). This section stays the log; the map links it.

From M1 to M3:

- `Painter::new` takes `&mut dyn TextSystem` (was `&mut TextCache` plus a global scale); the painter
  has a `scene` field (the display list) instead of GPU geometry;
- `FrameRenderer::new(gpu, format)` and `FrameRenderer::draw(gpu, text, scene, target, params)` /
  `draw_with(..., customs)` (a renderer per target, a scene instead of a painter);
- `Gpu::new(instance, compatible_surface)` (no window; `None` is headless), `Gpu::end_frame(text)`;
- `WindowSurface` and `Acquired` replace the surface held inside `Gpu`;
- `TextCache::new(fonts, ui_family, mono_family)` without a scale; `set_scale` is gone; scale is an
  argument of `TextSystem::prepare` and `measure`; new `TextKey`;
- `edge_at` returns the core's `ResizeEdge` (was winit's `ResizeDirection`); `resize_direction`
  maps it for winit;
- `BackdropRequest` (core) is what a glass menu records; the blur's own uniform is private;
- `theme::DARK`, a neutral alias of `lunegit_dark::THEME`;
- new: `RawInput`, `FrameOutput`, `Translator`, `OutputState`, `Backdrop::apply`, `WindowBackdrop`,
  the `testing` module.

Since 0.7.2 (iOS platform layer, D353 to D360; the workspace version is 0.7.3; `docs/consuming.md`, "0.7.2 to 0.7.3", is the migration map; additive, nothing breaks):

- `lune_ui_platform::mobile` (re-exported as `lune_ui::mobile`): `attach_to_scene` and `SceneAttach` (D354), `safe_area` (D355), `KeyboardInset` (`new`, `inset`; D357), `Pasteboard` (D358); every item exists on every OS, and off iOS each answers its neutral value. No `Lifecycle`: winit's `suspended` and `resumed` arrive under the scene manifest (D356);
- `lune_ui_core::input::ClipboardBackend` (`read`, `write`), the OS clipboard as a core trait; `lune_ui_winit::clipboard::Backend` is the same trait at its old path, and `Clipboard::with_backend` is documented (D358);
- the demo (`apps/demo`): the iOS scene manifest in `ios/Info.plist`, the per-frame insets and the keyboard field, the accessibility feature `access` (D359). The demo's dependencies are unchanged;
- `lune-ui-platform`: the iOS-only dependencies `objc2` 0.6, `objc2-foundation`, `block2`, `objc2-ui-kit` and `objc2-core-foundation` (D353, D357); no other target compiles them.

Since 0.7.0 (touch input, gestures and scroll physics, D343 to D352; the workspace version is 0.7.1; `docs/consuming.md`, "0.7.0 to 0.7.1", is the migration map; additive, nothing breaks):

- `lune_ui_core::input`: `Event::Touch(TouchEvent)`, `Event::SafeArea`, `Event::KeyboardInset` (`#[non_exhaustive]` `Event`), `TouchEvent`, `TouchId`, `TouchPhase`, `PointerKind` (D343, D345). `Ui::pointer_kind`, `Ui::safe_area` and `Ui::keyboard_inset` read them (D344, D345); `testing::ScriptedInput` gains `touch_start`, `touch_move`, `touch_end`, `touch_cancel`, `touch_force`, `safe_area` and `keyboard_inset`;
- `lune_ui_core::ui`: `Ui::release_velocity`, `Ui::set_drag_axes`, `Ui::pinch` and `ui::Pinch` (D348, D349), `Ui::with_scroll_physics` (D350, D351); the pointer machine's touch rules are in `ui/pointer.rs` and the touch reducer in `ui/touch.rs`;
- `lune_ui_core::motion`: `Decay`, `DampedSpring`, `rubber_band`, `rubber_band_inverse`, `conformance_at` and `conformance_of_at` (D347); `widgets::scroll_area`: `ScrollPhysics` and `Overscroll` (D350);
- `lune-ui-winit`: `Translator::set_touch_enabled` and `touch_enabled`, off at start, so an app that does not ask gets 0.7.0's behaviour (D346);
- the gallery: a `touch` page and ten `phone-touch-*` scenes at 402 by 874 logical px (`page::PHONE`, D351), with a 60 and 120 Hz equality test.

Since 0.7.3 (mobile support M5, touch-ready widgets, D361 to D368; the workspace version is 0.7.4, released with M6, D376; `docs/consuming.md`, "0.7.3 to 0.7.4"; for an app that never turns touch on, nothing changes):

- `lune_ui_core::text_edit`: `EditActions` (`#[non_exhaustive]`, `cut`, `copy`, `paste`, `select_all`; D364);
- `lune_ui_core::ui`: `Ui::edit_command` (queues an `EditCommand` for a text widget, applied by its next call through that widget's own path; D364) and `Ui::edit_actions` (what a text widget allows; D364); the slider, the scrollbar thumb and the split divider claim their axes with `Ui::set_drag_axes` (D362);
- the touch rules, read only for a touch press (the 44 pt target, focus on tap, the long-press drag, the act on tap, the tooltip under a resting finger, the tap caret, word and handles of a text widget; D361 to D364), in `ui/pointer.rs`, `ui.rs`, the widgets (the text widgets among them) and `tooltip.rs`;
- the scroll area under the on-screen keyboard extends its y range by the covered part and reveals the focused field (D365); the overlays place inside `Ui::safe_area` and above `Ui::keyboard_inset` (`Ui::overlay_bounds`, crate-private; D365);
- the gallery: the `touch-widgets` page and eleven `phone-widgets-*` scenes (D366).

Since 0.7.3 (mobile support M6, mobile components, D369 to D375; released as 0.7.4, D376; `docs/consuming.md`, "0.7.3 to 0.7.4"; for an app that never calls them, nothing changes):

- `widgets::gesture_track` (crate-private): `Track` (follows a finger 1:1 with a rubber band, releases into a damped spring carrying the finger's velocity to a picked stop, `go_to` under the frame's motion tier) and `Ui::pan_region` (a scroll-only region with pan axes, read through `Ui::pan`); the motion-row harness `tests/mobile_motion.rs` drives each component at 60 and 120 Hz into `conformance_of_at` (D369);
- `widgets::nav_bar`: `NavBar`, `NavAction`, `NavBarResponse`, `Ui::nav_bar`, `HEIGHT` (44 px at the rect's bottom, the title centred, up to three action buttons; D370);
- `widgets::tab_bar`: `TabBarItem`, `TabBarResponse`, `Ui::tab_bar`, `HEIGHT` (49 px at the rect's top; one roving tab stop, `reselected`, `context`; D370);
- `widgets::bottom_sheet`: `Detent`, `BottomSheet`, `SheetResponse`, `Ui::bottom_sheet` (a modal sheet over `Ui::overlay`, detents, a drag, a dismissal that slides out; D371);
- `widgets::nav_stack`: `NavStackResponse`, `Ui::nav_stack`, `Ui::nav_stack_pop` (push, pop and edge-swipe back over the levels the app owns; each covered level kept alive; D372);
- `widgets::pager`: `PagerOptions`, `PagerResponse`, `Ui::pager` (horizontal pages that follow the finger and snap by one page, a row of dots; D373);
- `widgets::swipe_actions`: `SwipeAction`, `SwipeActions`, `SwipeEdge`, `SwipeResponse`, `Ui::swipe_actions` (leading and trailing actions a swipe reveals, a full swipe, `context`; D374);
- `widgets::pull_to_refresh`: `RefreshResponse`, `THRESHOLD` (64), `BAND` (56), `Ui::pull_to_refresh` (a touch pull past 64 px fires `refresh`; a band holds a spinner while the app refreshes; D375), with a crate-private overscroll reader in `scroll_area`;
- the gallery: the `Mobile` sidebar group after Labs, its seven pages and 28 `phone-*` scenes (D370 to D375).

Since 0.7.4 (mobile support M7, demo mode, D415 to D419; the workspace version is 0.7.5, D419; `docs/consuming.md`, "0.7.4 to 0.7.5"; for an app that never calls it, nothing changes):

- `lune_ui_core::playback` (re-exported as `lune_ui::playback`): `Script`, `Player`, `Advance`, `Contact`, `draw_touches` and the constants `SAMPLE`, `TAP_HOLD`, `DRAG_SETTLE`, `FADE`, `TOUCH_ID_BASE` (D415, R-core-13): scripted input in app time, played through `RawInput.events`;
- the demo (`apps/demo`): a three-tab phone app, its `--demo` tour with 16 checked marks, `--loop`, `--touches`, `--exit-after-demo`, `--dump` (D416, D417); `scripts/ios-sim.sh --demo` (D418); `docs/demo-mode.md`.

Since 0.8.1 (tab marks and the new-tab context report, D452; the workspace version is 0.8.2, D453; `docs/consuming.md`, "0.8.1 to 0.8.2"; additive, nothing breaks):

- `lune-ui-core`: `widgets::tab_strip` gained `TabStripExtras::with_marks` and its field `marks` (a leading `MenuMark` per tab key, drawn by `menu::paint_mark`, which is now `pub(crate)`; a marked tab is `MARK + MARK_GAP` wider), the constant `MARK_GAP` and `TabStripReport::new_context` (the new-tab button's rect on a secondary click or the show-menu action; both structs are `#[non_exhaustive]`).
- the gallery: the scenes `tab-strip-marks` and `tab-strip-new-context` and the tab-strip page's "Tab marks" knob; 102 pages and 549 scene names.

Since 0.8.0 (split button, menu sections and marks, D447 to D450; the workspace version is 0.8.1, D451; `docs/consuming.md`, "0.8.0 to 0.8.1"; additive, nothing breaks):

- `lune-ui-core`: `widgets::menu` gained `MenuLine`, `MenuItemExtras`, `MenuMark`, `Ui::menu_lines`, `menu_lines_size` and the constants `SECTION`, `MARK` and `MARK_RADIUS` (D447; inside `menu.rs` lines are the one row shape and every older function wraps its rows); the module `widgets::split_button` (`SplitButton`, `SplitButtonResponse`, `Ui::split_button`, `menu_place`, `width`, `ARROW_WIDTH`, `ARROW_GLYPH`; catalogue entry `widget.split-button`) and `icon::CHEVRON_UP` (D448); `widgets::tab_strip` gained `TabStripExtras::with_new_menu` and `with_new_menu_open` (two fields on a `#[non_exhaustive]` struct), `TabStripReport`, `Ui::tab_strip_report` and `NEW_ARROW`, and its "+" now goes through `Ui::split_button` in every case (D449); `widgets::radio_group` gained `RadioChoice`, `Ui::radio_group_with`, `height`, `DESCRIPTION_LINE` and `DESCRIBED_ROW_HEIGHT` (D450). No existing item changed: each feature is a new `#[non_exhaustive]` type beside the exhaustive one apps build by literal, and the old functions draw as before;
- the gallery: the page `split-button` (7 scenes), `menu-sections-marks`, `radio-group-described`, four `tab-strip-new-menu*` scenes and the tab-strip page's "New-tab menu" knob; 102 pages and 547 scene names.

Since 0.7.8 (attention and notice cues, D442 to D445; the workspace version is 0.8.0, D446; `docs/consuming.md`, "0.7.8 to 0.8.0"; additive, nothing breaks):

- `lune-ui-core`: `Theme::attention` and `Theme::on_attention` (roles, no new field; D442); `widgets::tab_strip` gained `TabStripExtras`, `Ui::tab_strip_with` and the cue constants (D442); `widgets::toast` gained `ToastExtras`, `Toasts::push_with` and `update_with`, `ToastStackOptions`, `Ui::toasts_with` and the queries `Toasts::live`, `contains` and `is_live` (D443); the module `widgets::message_list` (`MessageRow`, `Ui::message_list`, `Ui::message_list_header`, `row_height`, `height`; catalogue entry `layout.message-list`; D444); `widgets::button` gained `IconButtonExtras` and `Ui::icon_button_with` (D445); two string keys, `luneui.tab-strip.attention` and `luneui.message-list.unread`. No existing item changed: each feature is a new `#[non_exhaustive]` struct beside the exhaustive one apps build by literal;
- the gallery: the page `message-list` and seven scenes (`tab-strip-attention`, `tab-strip-attention-pop`, `toast-notifications-notice`, `toast-notifications-notice-title`, `message-list-rest`, `message-list-scrolled`, `button-icon-badge`); 101 pages and 534 scene names.

Since 0.7.7 (system-monitor widgets and tray text, D435 to D440; the workspace version is 0.7.8, D441; `docs/consuming.md`, "0.7.7 to 0.7.8"; additive, nothing breaks):

- `lune-ui-core`: the modules `widgets::ring_gauge`, `widgets::sparkline` and `widgets::battery` (one `Ui` method each, `#[non_exhaustive]` options with `new` and `with_*`; D435 to D437, catalogue entries `data.ring-gauge`, `data.sparkline`, `data.battery`), and `KvRow` with `Ui::kv_rows` in `widgets::kv_list` (D438; `Ui::kv_list` is the same code over rows with no swatch); three string keys, `luneui.ring-gauge.name`, `luneui.sparkline.name` and `luneui.battery.name`;
- `lune-ui-platform`: `Tray::set_title` and `Tray::shows_title`, with the Windows tooltip fold in `tray.rs` (D439);
- the gallery: the pages `ring-gauge`, `sparkline`, `battery` and `system-monitor` (D440), the smoke's Title step and the `text_icon` recipe (`apps/gallery/src/popover.rs`); 100 pages and 527 scene names.

Since 0.7.6 (the web target, D425 to D434; the workspace version is 0.7.7, D434; `docs/consuming.md`, "0.7.6 to 0.7.7"; additive, nothing breaks):

- `lune-ui-winit`: `Clipboard::with_wake`; on wasm `Clipboard::new()` is the page's `navigator.clipboard` (`platform/clipboard_web.rs`; replies in request order, the 32 MiB cap kept; D428); `control_flow` takes `web_time::Instant` on wasm (D425);
- `lune-ui-platform`: the `web` module (`TextInput`, `keymap`; D429, D430), re-exported as `lune_ui::web`; `PopoverWindow::wrap` answers `Err` on wasm (D430);
- `lune-ui-wgpu`: wgpu's `webgl` feature on wasm only (D425);
- the apps and scripts: `apps/web-demo` (D431 to D433), the web shell of `apps/demo` (D426), `scripts/web-build.sh`, `scripts/web-run.sh`, `scripts/web/run.mjs` (D427), the `web` half of `scripts/check-targets.sh`, and the CI `web` job.

Since 0.7.5 (mobile support M8, Android run time, D420 to D424; the workspace version is 0.7.6, D424; `docs/consuming.md`, "0.7.5 to 0.7.6"; no public item changes, nothing for an app to do):

- `lune-ui-platform`: `platform/mobile/android.rs` gives `mobile::safe_area`, `KeyboardInset` and `Pasteboard` their Android bodies (content rect, a split baseline, `ClipboardManager` through JNI; D422), with two Android-only dependencies, `jni` and `ndk-context`;
- the demo (`apps/demo`): the Android manifest, the launch-arguments file, the surface dropped on `suspended` (D420, D421), a tour that holds at slow frame rates (D423); `scripts/android-emu.sh` (D420, D423).

Since 0.6.2 (window depth, D328 to D336; the workspace version is 0.7.0; `docs/consuming.md`, "0.6.2 to 0.7.0", is the migration map; breaking):

- `lune-ui-wgpu`: `SurfaceDepth` (`#[non_exhaustive]`) and the `SurfaceOptions` fields `depth`, `display_bits`, `opaque`; `WindowSurface::depth()`; the format resolution is a pure function over the surface's formats and colour spaces, the alpha mode and the display's depth, configured in the sRGB colour space (D328). `Auto` is 8-bit on a glass window on every OS (D329, D330). `FrameRenderer::for_surface`, `with_display`, `follow`, `follow_target`; `dither_lsb(format, display_bits)` is `max(format step, display step)` and `Gpu.formats` is keyed by (format, dither amplitude) (D333); `dump::read_rgba` reads the deep formats and `read_rgba_f32` keeps their precision (D334); `Gpu::new` asks for `TEXTURE_FORMAT_16BIT_NORM` and `TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES` where the adapter has them;
- `lune-ui-platform`: `desktop::display_depth(window)` (D331); the `objc2-app-kit` feature `objc2-core-foundation` on macOS;
- `lune-ui`: nothing added (`lune_ui::surface` is a re-export, `lune_ui::desktop::display_depth` is reached through the existing merge, D332);
- the gallery: the main window's depth switches live between frames and follows its monitor (D335), a global "Surface depth" setting, and the Labs pages "Window depth" (`lab-depth`) and "Gradient banding" (`lab-banding`) (86 pages, 453 scene names).

Since 0.6.1 (gradients and soft shadows, D323 to D327; the workspace version is 0.6.2; `docs/consuming.md`, "0.6.1 to 0.6.2", is the migration map; additive, nothing breaks):

- `lune_ui_core::paint`: `Painter::linear(r, radius, from, to, angle)`, `Painter::radial(center, radius, inner, outer, falloff)`, `Painter::shadow(r, radius, sigma, color)` and `Falloff` (`#[non_exhaustive]`: `Linear`, `Smooth`, `Gaussian`). They record as new private `Op` variants and draw as `Shape`s of kinds 2 (linear), 3 (radial) and 4 (shadow) in `Shape.params[0]`, the second colour in `Shape.under`; no `Shape`, `Scene` or `Globals` field is added. A renderer of its own that reads `Scene` must learn kinds 2 to 4 (`scene.rs` documents them);
- `lune-ui-wgpu`: `fs_shape` evaluates the three kinds per pixel (the shadow by erf in x and 16 slices in y, the quad padded by `4 sigma + 1` px) and dithers them with an 8x8 Bayer pattern whose amplitude is a WGSL `override dither_lsb` set per target format (`dither_lsb(format)` in `gpu.rs`: 8-bit unorm 1/255, `Rgb10a2Unorm` 1/1023, `Rgba16Unorm` 1/65535, none for sRGB and float formats; D326). A plain fill is unchanged;
- the gallery: the `gradients` page (five scenes; 84 pages, 450 scene names) and `the_dumped_linear_fade_has_no_bands`, which measures the dumped `gradient-linear-fade`.

Since 0.4.0 (frame pacing, D298 to D300; the workspace version is 0.5.0; `docs/consuming.md`, "0.4.0 to 0.5.0", is the migration map):

- `lune_ui_core::motion::Cadence` (`Cadence::BUSY`, 30 a second; `Cadence::hz`; `Cadence::next_tick`, the grid of whole multiples of 1 s / n of app time); `FrameConfig` gains `busy_cadence` (a literal outside the toolkit stops compiling); `Ui::request_busy_frame(rect)` is a busy loop's request; `Repaint::paced(now, rate)` moves a `Now` to the next tick; `testing::UiHarness` gains `busy_cadence`. Busy loops (the tab shine, the busy cue, the spinner, the indeterminate bar) report `At` where they reported `Now` (D298);
- `lune-ui-wgpu`: `SurfaceOptions { present_mode, frame_latency }` (default `Fifo`, 2), `WindowSurface::with_options`, `options`, `set_options`; `new` is unchanged. An unlisted present mode falls back to `Fifo`. `acquire` drops a suboptimal texture before it reconfigures, and no configure runs while a texture from `acquire` is alive (D299);
- the gallery: `gallery --pace-probe` times the frame pacing on the real renderer in four phases; its reading is in `render.surface` (D299).

Since 0.3.0 (font smoothing, D294 to D297; the workspace version was 0.4.0; `docs/consuming.md`, "0.3.0 to 0.4.0", is the migration map):

- `FrameParams` gains `text: lune_ui_core::text::TextRendering` (default `TextRendering::SMOOTH`: no hinting and stem darkening, the look is new) and `CustomFrame` gains
  `text`, the effective setting; `TextRendering::OFF` draws the 0.3.0 look. New in the core: `TextRendering`, `StemDarkening`, `GlyphParams` (pure values, D296);
- `lune-ui-wgpu`: `GlyphRasterizer` (also `lune_ui::text::GlyphRasterizer`), `TextCache::rasterize(key, &mut GlyphRasterizer, TextRendering)` (was `rasterize(key, swash)`),
  `Gpu::glyph_atlas_size` (a diagnostic). The private `glyph` module is glyphon's renderer, vendored; `glyphon` is not in the tree (D294);
- the gallery: a TEXT section in the showcase's global settings, and `--dump` reads `LUNEUI_GALLERY_TEXT` (D296).

Since the library pass (D255 to D282; the workspace version stays 0.2.0, no consumer had adopted it; `docs/consuming.md`, "API changes of the library pass", is the same list as a migration map):

- Layers and the display list: `LayerId::Outside` is 5 and `Toast` 6, `LAYER_COUNT` 7 (code that indexes `Scene::layers` by number moves again); `Ui::outside_modals`
  (D259). `Scene` gains `overlays: Vec<OverlayLayer>` with `Scene::in_order` (the one list every renderer walks), `merged`, `floor` and `backdrops`; `scene.layers[id]` is
  what was drawn on `id` outside any overlay; `Scene::backdrop`, `Scene::split` and `BackdropRequest::layer` are gone, a `Layer` holds its own `backdrops` and every
  request stands (D256, D257);
- the painter: `frost`, `frost_radii`, `fill_joined` and `clip_rect` are new; `acrylic` and `acrylic_radii` draw as `frost` anywhere but the fixed `Base` layer (D258);
  `Painter::on` changes only the layer and keeps the clip stack, so `Stage::on` of the gallery is gone (D265); a ring's width follows the transform's scale (D277);
- the frame: `FrameParams` gains `noise_opacity` and `blur: BlurLimits` (use `FrameParams::default()` and set what you mean), `GlassLayer` gains `curve:
  LuminosityCurve` (`LuminosityCurve::AVALONIA`), and the shader's noise constant is the value in `Globals` (D264);
- `Ui` and `testing`: `Ui::tab_scope(order, f)` (D267), `Ui::flyout_window_in` and `Ui::menu_window_in` (D266), `testing::hit_regions` and `HitRegion`, `testing::flattened`,
  `fill_shapes` and `fill_covers`; `OutputState::apply(window, out, ui_scale)` sends the input-method area in physical pixels; `caption_rect` places from the window's own
  origin (D266); `EditLayout::extend_hit` (a provided method, D280); `RowHeights::splice` (D279); `ScrollOptions::bar_room` (D279);
- theme: new `tree_guide` (#FFFFFF14), `selection_radius` (3) and `selection_pad` (2) and the file key `MenuGlassBackground` (47 keys in all); `menu_popup_border` is
  #FFFFFF1F; gone are `dropdown_bg`, `toast_bg`, `toast_border`, `window_fallback`, `on_accent_text`, `accent_hover`, `lunegit_dark::INACTIVE_FALLBACK`,
  `TAB_HEADER_HEIGHT` and `BODY_PADDING`, and the keys `BackdropDark`, `ToastBackground`, `ToastBorder` and `WindowFallbackBackground` are unknown keys now (a file that sets
  one loads, with the key in `skipped`); a `Theme { .. }` literal outside the toolkit follows (D260, D261, D262, D269, D271, D272, D276);
- widgets: `DialogGlass` is `{ fill, noise }` with `DialogGlass::of(&Theme)`; `DialogOptions::scrim_blur` defaults to true; `Surface::Panel`, `popup_panel`
  and `DropdownOptions::glass` are gone; `PageOptions`, `ToolbarOptions`, `SidePanelOptions`, `SettingsPage` and `BoardOptions` lose `active`; `RingKind::PrimaryButton` and `Edge::on_accent` are
  gone and `ButtonLook::of` follows Lunegit's dialog buttons; `Tab::progress` shines the title (`SPINNER_SIZE` and `SPINNER_MARGIN` are gone); `TreeOptions` gains `guide_style`
  and `chevron`; `KvOptions` gains `copy`; `SidePanelOptions` gains `card_moves`; the modules `widgets::selection` and `widgets::shine` are new (D260 to D275, D281);
- behaviour with no signature change: the hold on `Raised` and the one order for "above" (D255, D263), `Painter::on` and the clip, a footer button at least 80 wide with the
  primary on the right, an overlay in a disabled scope dimmed (D277), a key before a release in the same frame belongs to the press (D278), the table's rows keep their
  measured heights and a focused row stays alive out of view (D278), a hit inside a multi-glyph cluster goes by the cluster's midpoint and a drag right of a cut row reaches
  its end (D280), the panes of a split draw the size the frame ends with (D281);
- scenes: 438 names. `unfocused`, `window-inactive-wane` and the five `*-inactive` page scenes (D262), `popover-glass` and `dropdown-glass` (D260) are gone; `window-caption-inactive`, `dialog-scrim-plain`,
  `tab-strip-shine-mid`, `tree-view-straight`, `tree-view-on-hover`, `tree-view-chevron`, `kv-list-copy`, `lane-graph-advanced` and three selection scenes are new. The pixel gate's allow list for the whole pass is D282's.

Since M11 (D234 to D245; nothing public was removed; the workspace version is 0.2.0, D238):

- `Ui::caption_buttons(key, win, CaptionOptions) -> Option<CaptionButton>` and the types `CaptionButton` and
  `CaptionOptions` (`widgets::caption`, D240); `window::CAPTION_BUTTON_WIDTH` and `CAPTION_GLYPH_SIZE` (and the crate-private `caption_rect`) are
  the geometry both forms share; `luneui.window.minimize`, `maximize`, `restore` and `close` join the default strings;
- `Gpu::is_lost(&self) -> bool` (D241; the callback sets an `Arc<AtomicBool>`, no `unsafe`);
- `testing::scripted_input_contract`, the fourth contract suite beside the text, image and backdrop ones;
- the wheel's region rule takes a hit's call-order tag as well as its layer (F11, `h.tag >= tag` beside `h.layer >= layer`), so a wheel over a fit composite in a top popover does
  not reach a list in a popover under it;
- `stepper`, `slider`, the search picker's trigger, the tab strip and the star rating take their keys through `activation_keys`,
  `consume_plain_key` or the slider's event filter: they take every key enabled or disabled and act only when enabled, and a chord on
  them is a shortcut ("Disabled keys");
- gallery: `UiScene.scale` is `f32` and the 74th page `window` adds seven scenes; `apps/gallery/src/catalogue.rs` is the catalogue check;
- `scripts/export-snapshot.sh` (D239); every public function, method, type, trait and module has a doc comment and `cargo doc`
  is clean under `-D warnings` (D242).

Since M10 (D204 to D227; nothing public was removed; `Theme` gained a field, so a `Theme { .. }` literal outside the toolkit needs `glass`):

- new core modules `json` (`parse`, `Value`, the `MAX_*` limits) and `tray` (the raster, placement and click rules), and the file `theme/file.rs`; `strings` gains `Catalog`, `StringTable::overlay` and `iter`, `audit_template`;
- `Theme` gains `glass: ThemeGlass { window, panel, card }` (the preset's are the existing consts, which stay), `Theme::from_json`, `Theme::with_acrylic(AcrylicLevel)` and `COLOR_KEYS`; derived tokens follow their source colour when a file sets it (D208); a frame whose `FrameConfig.theme` differs from the last frame's snaps every `animate_color` to its target (D209, `UiStore` keeps the last theme);
- `Event` gains `FileHover`, `FileHoverCancelled` and `FileDrop` (`PathBuf`; D211) and `ScriptedInput` the builders for them; `lune_ui_winit::input::keymap()` replaces the app's own `cfg!(target_os)` (D212); `OutputState::plan_output` is the pure change detection (`OutputPlan`);
- `lune_ui::clipboard` (`Clipboard::service`, `MAX_PASTE_BYTES`), `lune_ui::access` (merged: the core model plus, with the facade's `accesskit` feature, `AccessBridge`, `tree_update`, `action_from`), `lune_ui::tray` (merged: the core half plus `Tray`, `TrayImage`, `TrayRect`, `TrayEvent`) and `lune_ui::popover` (`PopoverWindow`, `frontmost_app`); `lune_ui_winit::popover_attributes`, `lune_ui_platform::material::apply_rounded`;
- `Ui::flyout_window`, `Ui::menu_window`, `menu_size` (public); `WidgetId::from_value` (D216);
- the tray icon: at scale 1 the dot's centre is 14, on the pixel grid (D226, refining D218's "flush at the corner"); the icon is the CPU raster, not the painter (D218);
- the gallery's clipboard stub (D107) is gone (D215).

Since M9 (D177 to D199; nothing public was removed or changed in signature):

- new widgets with a `Ui` method each: `code_editor` (`Ui::code_editor`, `code_line_rect`; `CodeOptions`, `LineBand`), `code_block`
  (`Ui::code_block`, `code_block::height`; `CodeBlockOptions`), `markdown` (`Ui::markdown`, `is_actionable`; `MdBlock`, `MdInline`,
  `MdItem`, `MdTask`, `MdRow`, `MdAlign`, `MdImage`, `MdOptions`, `MdResponse`) and `diff_view` (`Ui::diff_view`, `diff_selected_text`,
  `pair_rows`, `widest_chars`; `DiffLine`, `LineKind`, `DiffMark`, `SplitRow`, `DiffMode`, `HunkAction`, `DiffOptions`,
  `DiffResponse`); `widgets::text_lines` (`HighlightSpan`, `Highlighter`, `PlainHighlighter`); core gains `code_doc::CodeDoc`;
- `Style.italic` and `Style::italic()` (D189, additive to C2): hashed in the text key, mapped to the face's style in
  `lune-ui-wgpu`, ignored by `FakeText`; no italic face ships, so the shaper skews;
- `TextEdit` is generic over the text: `EditText` and `EditBuffer`, implemented for `str`, `String` and `CodeDoc`;
  `EditLayout::lines_near` (provided) and `TextEdit::takes(&cmd)` are new (D180, D177);
- text readers consume then gate (D177): `begin_edit` and `selectable_text` take their keys in a disabled scope and act on none,
  so `text_field`, the filter bar's and the palette's box, `text_area` and the selectable text hold D140's rule;
- a wheel delta routes per axis (D178, C4): the topmost scroll region live on that axis takes it (`HitRecord.scroll_axes`),
  so a sideways-only code block or table inside a document no longer swallows the vertical wheel, and a sideways swipe over a
  vertical composite reaches the area around it (the M8 limit is closed);
- the list frame gains `RowCtx.scroll_x` and, crate-private, `ListStyle.fill`, `identity` and `link`
  (the pixel scroll link of two panes, D184); `selectable_text` selects by position whenever the joined spec equals the full
  text, multi-run too (D187);
- six `Theme` tokens: `link`, `code_inline`, `diff_added`, `diff_removed`, `diff_added_mark`, `diff_removed_mark` (D190); `icon`
  gains `REMOVE`; `strings` gains the `luneui.code-block.*`, `luneui.code-editor.*`, `luneui.markdown.*` and
  `luneui.diff-view.*` keys, among them `pane-old` and `pane-new`, the suffix of a split diff pane's table name (D199);
- no scene that existed before M9 changed: the pixel gate against the M8 tip reads 332 identical and 57 new.

Since M8 (D160 to D176; nothing public was removed or changed in signature):

- new widgets with a `Ui` method each: `table` (`Ui::table`, `table_state`, `table_selection`; `columns`, `Cell`,
  `CellTone`, `TableColumn`, `ColumnWidth`, `SortKey`), `bar_chart` (`Ui::bar_chart`, `bar_chart::height`),
  `pie_chart` (`Ui::pie_chart`, `pie_chart::sweeps`), `lane_graph` (`Ui::lane_graph_row`, `lane_graph::paint`, `width`,
  `edge_points`) and `kanban_board` (`Ui::kanban_board`, `kanban_board::landed_index`);
- `drag` gains `edge_step` (the strip's zone math moved out, `ReorderDrag` calls it) and `FreeDrag::pressed`;
  `free_drag_gesture` reports a press and its release in one frame as a click; `Ui::drag_ghost` and `ListStyle` are
  crate-private;
- `scroll_area` reads only synthetic keys in its line loop (a real arrow on a focused area no longer scrolls, F18) and
  serves a focused child in a disabled scope; `virtual_list` and the combo consume then gate (D160);
- `icon` gains `ARROW_UP`, `ARROW_DOWN`, `ACCOUNT` and `NOTE`; `strings` gains `luneui.bar-chart.name`,
  `luneui.pie-chart.name` and four `luneui.kanban-board.*` keys; no `Theme` token was added;
- Escape cancels a live pointer drag before the overlay around it dismisses (D175): `UiStore.gesture_live`, set through the
  crate-private `Ui::note_live_gesture` by `drag_gesture`, `free_drag_gesture` and the splitter while they drag, read and
  cleared at each `begin`, and an Escape counts for it only while the capture holds at the key (D176);
- a composite that nests an area and knows its extent disables an axis with nothing to scroll (`Bars::unless_fits`, D176), so it
  registers no scroll sense and the delta reaches the area around it: the board and its columns, `virtual_list`, the table,
  `tree_view`, `tab_strip`, `text_area`, `toast_history`. Not these, and why, in D176: `page`, `settings_page` (measured extent,
  made to be the outermost area; nested, one that fits keeps the delta), the dropdown list, the search picker's rows, the palette's results, the toast log (overlays). The proof is
  `tests/c4.rs` `nested_wheel` and the board's tests in `widget_kanban_board`;
- no scene that existed before M8 changed: the pixel gate against the M7 tip reads 305 identical and 27 new.

Since M7 (D137 to D154):

- `LayerId::Raised` is a sixth layer between `Modal` and `Toast` (`Toast` is 5 now, `LAYER_COUNT` 6, `SCENE_LAYERS`
  unchanged); code that indexes `Scene::layers` by number moves with it. `Scene::split()` is the one place the
  renderer and the fake read the offscreen split; `BackdropRequest` gains `layer`, `sigma` and `saturation` (0 means
  the frame's) and `Painter::backdrop_with` sets them; `Painter::acrylic_radii` cuts one corner;
- `Node` gains `level` (every `Node` literal says `level: None`); `Ui::node` marks a disabled scope's nodes;
  `Ui::icon_button_sensed`; `testing::disabled_violations`;
- `MenuRow::Entry(MenuItem)` and `MenuRow::Header` join `MenuRow::Item` (kept); `Ui::menu_with`, `dropdown_with`,
  `dialog_with` and `Surface::Glass` on the popover; `Ui::menu` calls `menu_with`;
- new widgets with a `Ui` method each: `flyout`, `toasts` and `toast_history`, `command_palette`, `page`, `panel`,
  `sidebar`, `side_panel`, `icon_rail`, `split_panes`, `tree_view`, `settings_page`; `stat` and `kv_list` gain the
  measures the flyout needs;
- `Theme` gains `menu_item_pressed`, `menu_text_disabled`, `toast_bg`, `toast_border`, `toast_info`, `toast_success`,
  `toast_warning`, `toast_error`, `toast_log_bg`, `toast_log_fg`, `dirty_indicator`, `count_badge` and `status_error`;
  `strings` gains `luneui.menu.name`, the `luneui.toast-notifications.*`, `luneui.command-palette.*` and
  `luneui.settings-page.*` keys; `icon` gains `CHEVRON_RIGHT`, `WARNING`, `ERROR`, `CLEAR_ALL` and `CIRCLE_SLASH`;
- `FilterOptions` gains `clear_unfocusable`; `Ui::activation_keys` and `Ui::nav_list` leave chords to the shortcuts (D157, D158);
- no scene that existed before M7 changed: each step passed the pixel gate at zero delta against its base, and the
  new scenes are the only ones the visual batches (steps 13 and 14) moved.

Since M6 (D113 to D136):

- `Sense` gains `skip_tab` and the constant `CLICK_ROVE`; `Ui` gains `rove_stop`, `rove_keys`, `rove_focus` (with
  `RoveAxis`) and `snap_f32` (a pointer-driven value that must not animate); `tab_stops` lists the focused
  child of a roving group;
- `text::elide` and `Painter::elide`; `Painter` gains `stroke_sweep` and `stroke_comet`; `ScrollOptions`
  gains `wheel_x` (a vertical wheel scrolls sideways, the tab strip's);
- `Ui::button_with` (`ButtonOptions`: kind, small, icon), `ButtonKind::Ghost`, `Ui::icon_button`
  (`IconButton`); `FieldOptions.chrome: FieldChrome::{Box, Bare}` for the filter bar's field (D116);
- new widgets with a `Ui` method each: `badge`, `status_dot`, `verdict_row`, `progress`, `spinner`, `callout`,
  `stat`, `stat_strip`, `kv_list`, `selectable_text`, `setting_row`, `item_row`, `list_row` (inside `virtual_list`), `form_field`, `steps`,
  `nav_list`, `radio_group`, `star_rating`, `slider`, `filter_bar`, `search_picker`, `tab_strip`, `toolbar`,
  `toolbar_label`, `banner` and `empty_state`; `Tone` is the shared tone recipe; `Font::Mono` is the mono
  face the app supplies;
- `Theme` gains `window_fallback`, `fg_subtle` and `status_error_light` (22 tokens in the in-crate token
  test); `strings` gains the `luneui.tab-strip.*`, `luneui.verdict-row.*` and `luneui.stat.no-data` keys;
  `icon` gains `SYNC`, `STAR_FULL`, `STAR_EMPTY` and `CLOSE`;
- the radio joins `focus-ring-kinds` (the only intended change of an existing scene since M5).

Since M5 (D91 to D109):

- `Event`, `FrameConfig` and `FrameOutput` grow: `FocusEvent` and the ordered focus queue, `Keymap` and
  `Shortcuts` in `FrameConfig`, `cursor`, `ime_area` and `fired` in `FrameOutput`; `Response` gains the
  press details; `Xform` gains `dx` and `dy` (a translate);
- `Painter` gains `push_clip`/`pop_clip` (clips nest), `push_clip_rounded`, `push_translate`, `image`,
  `image_rotated`, `text_rotated`, `dash`, `arc`, `sector`, `fill_path`, and the text queries
  `caret`, `text_hit`, `text_lines`, `segments`; `Scene` layers gain `fills` and `images`;
- `TextSystem` gains `caret`, `hit`, `lines` and `segments` (a fake and contract cases come with them);
- `ImageStore`, `FakeImages` and `image_store_contract` are new, and `Gpu` implements the store;
- `Theme` gains `text_selection` and the scrollbar thumb fills; `MotionTokens` gains `tooltip_delay`;
- new core modules `layout`, `shortcuts`, `text_edit`, `drag` and the widgets `scroll_area`, `scrollbar`,
  `virtual_list`, `popover`, `tooltip`, `text_area`; `lune-ui-wgpu` takes `unicode-segmentation` as a
  direct dependency (already in the lock through cosmic-text; the core still has none);
- `Ui::text_field` keeps its signature; `Ui::text_field_with` and `Ui::text_area` are the full forms;
  `dropdown::panel_rect` and `menu_layout` call `place`.

Since M4:

- `Painter` gains a transform stack (`push_xform`, `pop_xform`; `set_xform` replaces it with zero or
  one entry; one entry is bit-identical to the old single transform, D66), hit tags, an op recorder
  and faded acrylic: `scene::Acrylic { shape, opacity }` replaces the bare acrylic shape in
  `LayerGeometry::acrylic` (opacity 1 is the old replace blend, D67);
- `LayerId::Toast` is a fifth layer above `Modal` (`LAYER_COUNT` 5, `SCENE_LAYERS` unchanged, D54);
- `Event` gains `Access`, `ClipboardText`, `ClipboardUnavailable` (it is `non_exhaustive`);
  `FrameOutput` gains `repaint`, `clipboard`, `tree`, `focused`; `CursorIcon::ALL` lists the 36 icons;
- `Theme` gains the D58 colour fields and `font_title`, `line_title`, and the theme carries the
  motion tokens (`Theme::motion`);
- `TextCache::new` loads only the fonts it is given and no system font; `TextCache::with_locale`
  takes the shaping locale; with no font every text is an empty layout of zero size (D78, D79);
- `Gpu::upload` and `Uploaded` are crate-private (the app draws through `FrameRenderer`);
  `Gpu::new_with_features` asks for optional device features and reports what the adapter granted;
- the old Painter-API widget functions keep their paths, signatures and pixels; each widget file now
  also has a `Look`, `paint` and a `Ui` method (D60);
- new modules `ui`, `access`, `motion`, `strings` (see above), re-exported by the facade;
- `Token::Zero` (outside `Token::ALL`) is a zero-duration row; the dropdown's snap
  open and close use it so an overlay with no motion reports `Idle` at once (D80);

Since 0.6.0 (D304 to D318; breaking):

- `ImageItem` is `#[non_exhaustive]` and gains `part: Option<ImagePart>` and `sampling: Sampling`; `Painter::image_with(dst, id, &ImageDraw)` and `Painter::image_part` draw a part of a picture, nearest or linear by the draw (`Sampling::Auto` is D106's rule measured on the drawn part); a whole-picture draw is as before;
- `ImageStore` gains a required `update(id, at, &ImageData)` that writes a rect of a registered picture in place (the next frame drawn after it shows the new pixels); `ImageError` is `#[non_exhaustive]` and gains `UnknownId` and `OutOfBounds`;
- `WindowCommand` gains `SetSize { width, height }` and `SetAlwaysOnTop(bool)` (it is already `#[non_exhaustive]`); `lune_ui::window::panel_attributes`;
- new core modules `desktop` and `dock`; new `lune-ui-platform` modules `desktop` and `group`, and the `windows-sys` dependency on Windows (D314); `lune_ui::desktop` merges the core and platform halves. `RawInput` and `FrameOutput` do not change.

## Provenance of reworded comments

On the move, 12 comment lines that named the source app's look were reworded so library source
carries no app word (rule 1, D14). No identifier or behaviour changed; the original wording and
what it pointed at (paths are the files' current homes):

| File | Original pointed at |
|---|---|
| `lune-ui-core/src/lib.rs` (doc) | "styled after Lunegit"; the original pointed at Luneterm's glass-styling doc (not in this repo) |
| `lune-ui-core/src/lib.rs` (doc) | the `lunegit_dark` preset; its values are copied from Lunegit's `DarkTheme.axaml` and `App.axaml` |
| `lune-ui-core/src/backdrop.rs` (`Backdrop` doc) | Lunegit's `TransparencyLevelHint` (Avalonia) |
| `lune-ui-core/src/acrylic.rs`, `lune-ui-wgpu/src/gpu.rs`, `lune-ui-wgpu/src/shader.wgsl`, `lune-ui-platform/src/material/macos.rs` | "same pixels as Lunegit's", "match Lunegit", "Lunegit's conic stop table", "what Avalonia (and so Lunegit) uses": the Avalonia look Lunegit uses |
| `lune-ui-core/src/chrome.rs` | Port of Lunegit `Controls/Terminal/TerminalChromeGeometry.cs`, `BuildLoopFigure` |
| `lune-ui-core/src/icon.rs` | "Lunegit uses the Codicons icon pack" |
| `lune-ui-core/src/widgets/dialog.rs`, `lune-ui-core/src/widgets/mod.rs` | the Lunegit dialog and Lunegit's Fluent theme overrides (`DarkTheme.axaml`) |

Source of truth for the original text: `git -C <Luneterm> show 296cfdc:crates/lune-ui/<file>`.

## Pixel gates

A drawing change must not move pixels unless the look change is intended (hard rule 8, D11). Dumps
are PNGs written by offscreen readback (no screen capture). The working tree dumps on a headless
device (no event loop, no window, D30); a base revision from before M2 step 4 still opens a hidden
winit window, so a gate against such a base needs a logged-in macOS GUI session. Each gate writes
only under `target/`, except that `scripts/pixel-gate.sh` extracts its base source under `$TMPDIR`
(outside the repo, so no cargo config in the repo tree reaches the base build; D16 of the M2 plan).

| Gate | Proves | Compare | Exit codes |
|---|---|---|---|
| `scripts/pixel-gate-luneterm.sh` | M1 only: this repo's `lune-ui` drew the same pixels as Luneterm's. Phases: lock parity (every registry package in this repo's `Cargo.lock` is in Luneterm's lock at the rev; `--parity-only` stops here and still applies), run A (Luneterm's own crate), run B (the scratch clone's `lune-ui` repointed at this repo's crate), compare with Luneterm's `dump_compare`. Since M2 step 2 run B cannot build against the new API, so a full run exits 2 by design (roadmap D4) | `18 files, 18 identical, 0 differ, max delta 0` | 0 pass; 1 parity mismatch or pixel difference; 2 usage or setup error |
| `scripts/pixel-gate.sh [--base <rev>] [--allow <id>...] [--removed <id>...]` | A change since `<rev>` (default `HEAD`) leaves every scene `gallery --list` prints unchanged (438 at the library pass's close, 445 at 0.6.0's, 450 at 0.6.2's; the 14 legacy scenes stay on the Painter API, so the gate keeps proving the moved drawing code is untouched; scenes a later change adds are reported as new, D59). Dumps `git archive <rev>` and the working tree, compares with `dump-compare --allow-new`. `--allow <id>` names a scene whose frames may differ (reported only); an id not in `gallery --list` is an error; `--removed <id>` names a scene whose subject is gone: it must be in the base's dump and not in the candidate's list, and its base files move aside (D260) | `N files, M identical, K differ, max delta D` | 0 pass; 1 delta or scene missing from the candidate; 2 usage or setup error (a base without `apps/gallery` included: nothing to compare is not a pass) |
| `scripts/check-targets.sh [--skip-linux]` | The workspace lints and builds beyond the host: Windows `clippy` (needs the `x86_64-pc-windows-msvc` target) and Linux fmt, clippy and tests in a `rust:1.92` container. Not a pixel gate; it covers the code the host `cfg` hides | `windows: passed`, `linux: passed` or `skipped (<reason>)` | 0 every half that ran passed; 1 a check failed; 2 usage |

Dump file names: the gallery writes `<id>@<scale>x.png` (logical 1040x660; `gallery --list` prints
the 14 legacy names first, then the Ui pages' scenes: 62 names after M4, 152 after M5, 231 after M6, 305 after M7, 332 after M8, 389 after M9, 413 after M10, 431 after M11, 438 after the library pass, 445 after 0.6.0, 450 after 0.6.2); Luneterm's spike writes `NN-<name>@<scale>x.png` (18 scenes). `tools/dump-compare`
(`cargo run -p dump-compare -- <baseline> <candidate> [--max-delta N] [--allow-new]`) compares per
pixel, max channel delta including alpha; a file missing from the candidate, a file only in the
candidate (unless `--allow-new`), a size or colour-type mismatch or a delta above `N` (default 0)
exits 1; it prints `N files, M identical, K differ, max delta D`.

Text smoothing (D296) moved every text scene by design. Its gate is a method: `gallery --dump` reads `LUNEUI_GALLERY_TEXT` (`on` is `TextRendering::SMOOTH`, `off` is
`TextRendering::OFF`, unset is each scene's own value; any other value exits 2 before any dump), and
`LUNEUI_GALLERY_TEXT=off scripts/pixel-gate.sh --base 2c0e25c` (with `--allow` for the five `showcase-*` scenes, whose settings pane gained the text knobs, D254) must read zero delta:
smoothing off is 0.3.0's look at the final commit. That is zero delta on N of M scenes with the five showcase scenes unchecked (by eye); the counts are in `docs/STATE.md`. A dump at the default
against that base is a record of what the new look moved, not a gate. `tests/text_rendering.rs` R6 is the machine check that the setting does not reach drawing that has no text.
The vendoring of glyphon's renderer (D294) was gated at zero delta against `2c0e25c` before any look changed (439 of 439 identical).

Compatibility with a released version is a separate check, `scripts/check-compat.sh [--base <rev>]` (default `v0.7.0`, D342), because a drawing gate cannot see a removed function or a new
required trait method. Part 1 compares the public API of the five library crates at the base and in the tree from rustdoc JSON (`api-docs compat`, in `tools/api-docs`, which reuses its
pinned `rustdoc-types` and its walk of the public tree; types are compared through each crate's `paths`, never by an id or an as-written path), plus `rust-version` and the `winit` and `wgpu`
requirements; an item kind it does not handle fails as "cannot classify", never as a pass. Part 2 builds the base's gallery, `crates/*/tests` and `docs/` (the data files those tests read), unmodified, in a hybrid tree against the tree's
libraries and runs them. Part 3 dumps the base's gallery against the base's libraries and against the tree's, and `dump-compare` runs with no `--allow`. Part 1 (`--api-only`) is in the gate;
parts 2 and 3 are not (they build and dump the gallery twice) and run before a merge and in the done-when of a step that changes public API. `--self-test` feeds part 1 fourteen known breaks, each of
which must exit 1, and five known additions, each of which must exit 0. Like the pixel gate it writes only under `target/` and the base source under `$TMPDIR`.

Re-baselining: a deliberate look change passes the gate with `--allow <id>` for the scenes it
moves, and records the reason in `docs/DECISIONS.md` in the same commit (hard rule 8). Dumps are not
committed (D11).
