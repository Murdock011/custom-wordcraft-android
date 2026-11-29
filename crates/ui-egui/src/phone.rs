//! The phone layout, in Material 3: a narrow window (a phone held upright) gets a top app bar, a
//! floating toolbar and a bottom sheet in place of the ribbon, title bar, rulers, panes and status
//! bar. The page keeps its canvas and opens in Edit view. Every control runs a command id, so the
//! phone chrome adds no behaviour of its own.

use egui::{Align2, Color32, Context, CornerRadius, Layout, Margin, Order, Panel, Pos2, Rect, Sense, Ui, vec2};
use serde_json::{Value, json};

use crate::WordApp;
use crate::icons;
use crate::theme::{medium, regular};

mod tiles;
mod tools;

/// Opens All tools on Search (Search Commands on a phone).
pub(crate) fn open_tools_search(ctx: &Context) {
    tools::open_search(ctx);
}

/// Windows narrower than this (points) get the phone layout. A phone held upright is about 390 pt.
pub const MAX_WIDTH: f32 = 600.0;
/// Height of the top app bar (Material's small app bar), and in a window under 500 pt tall (a phone
/// turned sideways), where the page needs the room.
const APP_BAR_H: f32 = 64.0;
const APP_BAR_H_SHORT: f32 = 48.0;

/// The top bar's height in this window.
fn app_bar_h(ctx: &Context) -> f32 {
    if ctx.content_rect().height() < 500.0 { APP_BAR_H_SHORT } else { APP_BAR_H }
}
/// A Material icon button: 48 pt, the platform's touch target.
const ICON_BTN: f32 = 48.0;
/// The height of a list row (`list_row`): the Android minimum touch target, so it cannot go lower.
const LIST_ROW_H: f32 = 48.0;
/// Space between the floating toolbar and the bottom of the window.
const FLOAT_GAP: f32 = 16.0;
/// Material 3 colour roles for the phone layout, light or dark as the app's theme is.
#[derive(Clone, Copy)]
pub struct Md {
    pub primary: Color32,
    pub on_primary: Color32,
    pub primary_container: Color32,
    pub on_primary_container: Color32,
    /// The screen's surface: the top app bar and the page's background.
    pub surface: Color32,
    /// Bottom sheets and the navigation drawer.
    pub surface_low: Color32,
    /// The floating toolbar.
    pub surface_high: Color32,
    pub on_surface: Color32,
    pub on_surface_variant: Color32,
    pub outline: Color32,
    pub outline_variant: Color32,
}

fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// The Material 3 colour roles for the current theme. Brand blue as the primary colour.
pub fn md(ctx: &Context) -> Md {
    if ctx.global_style().visuals.dark_mode {
        Md {
            primary: hex(0xB7C4FF),
            on_primary: hex(0x0E2A8C),
            primary_container: hex(0x2D44B3),
            on_primary_container: hex(0xDCE1FF),
            surface: hex(0x121317),
            surface_low: hex(0x1B1C21),
            surface_high: hex(0x292A30),
            on_surface: hex(0xE4E2E8),
            on_surface_variant: hex(0xC8C5D0),
            outline: hex(0x918F99),
            outline_variant: hex(0x46464F),
        }
    } else {
        Md {
            primary: hex(0x3B5BDB),
            on_primary: hex(0xFFFFFF),
            primary_container: hex(0xDCE1FF),
            on_primary_container: hex(0x001A5C),
            surface: hex(0xFDFBFF),
            surface_low: hex(0xF6F3F9),
            surface_high: hex(0xECE9F0),
            on_surface: hex(0x1B1B20),
            on_surface_variant: hex(0x46464F),
            outline: hex(0x77767F),
            outline_variant: hex(0xC8C5D0),
        }
    }
}

/// A colour with the given opacity: the state layer drawn over a control on hover or press.
fn state(c: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), alpha)
}

#[cfg(test)]
thread_local! {
    static FORCE_DESKTOP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Tests only: draw the desktop layout on this thread whatever the window size, for upstream tests
/// of a short desktop window (under 600 pt tall), which this port would otherwise draw as a phone.
#[cfg(test)]
pub(crate) fn force_desktop(on: bool) {
    FORCE_DESKTOP.with(|f| f.set(on));
}

/// Whether the window is a phone: its shorter side is under the breakpoint, so a phone turned
/// sideways keeps the phone layout (a desktop or tablet window is wide and tall).
pub fn active(ctx: &Context) -> bool {
    #[cfg(test)]
    if FORCE_DESKTOP.with(std::cell::Cell::get) {
        return false;
    }
    let size = ctx.content_rect().size();
    is_narrow(size.x.min(size.y))
}

/// Whether a screen of `points` (width, height, at the display's own scale) is a phone: its shorter
/// side is under the breakpoint.
pub fn is_phone_screen(points: (f32, f32)) -> bool {
    is_narrow(points.0.min(points.1))
}

fn is_narrow(short_side: f32) -> bool {
    short_side < MAX_WIDTH
}

/// The state layer of a control: a tint over its shape on hover, a stronger one while pressed.
fn paint_state(ui: &Ui, rect: Rect, radius: u8, color: Color32, resp: &egui::Response) {
    let alpha = if resp.is_pointer_button_down_on() {
        30
    } else if resp.hovered() {
        20
    } else {
        return;
    };
    ui.painter().rect_filled(rect, CornerRadius::same(radius), state(color, alpha));
}

/// A Material icon button: 48 pt, a drawn icon, its name as the tooltip.
fn icon_button(ui: &mut Ui, m: Md, icon: &str, tip: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ICON_BTN, ICON_BTN), Sense::click());
    paint_state(ui, r, (ICON_BTN / 2.0) as u8, m.on_surface, &resp);
    icons::paint(ui.painter(), Rect::from_center_size(r.center(), vec2(24.0, 24.0)), icon, m.on_surface_variant, m.primary);
    // The name a screen reader or a test finds the button by is its tooltip.
    let name = crate::tl!(tip).to_string();
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name.clone()));
    resp.on_hover_text(name)
}

/// A Material text label button of at least `min_w` by 40 pt, in the primary colour.
fn text_button(ui: &mut Ui, m: Md, label: &str, color: Color32, min_w: f32) -> egui::Response {
    let font = medium(14.0);
    let text_w = ui.ctx().fonts_mut(|f| f.layout_no_wrap(label.to_string(), font.clone(), color).size().x);
    let (r, resp) = ui.allocate_exact_size(vec2((text_w + 24.0).max(min_w), ICON_BTN), Sense::click());
    paint_state(ui, r, 20, color, &resp);
    ui.painter().text(r.center(), Align2::CENTER_CENTER, label, font, color);
    let _ = m;
    resp
}

/// The top app bar: File (the Backstage), the document's name (with ` •` while it has unsaved
/// changes), then Undo, Redo and Save. Search is in the More sheet. In Read mode the page turns and
/// Edit Document take the place of Undo, Redo and Save.
pub fn top_bar(app: &mut WordApp, ui: &mut Ui) {
    let m = md(ui.ctx());
    let title = if app.has_document() {
        let stem = app.title_stem();
        if app.session.dirty { format!("{stem} •") } else { stem }
    } else {
        "WordCraft".to_string()
    };
    let height = app_bar_h(ui.ctx());
    Panel::top("phone_top_bar").exact_size(height).frame(egui::Frame::NONE.fill(m.surface).inner_margin(Margin::symmetric(4, 0))).show(ui, |ui| {
        ui.horizontal_centered(|ui| {
            if icon_button(ui, m, "file", "File").clicked() {
                let _ = app.run("ui.backstage", json!({"value": true}));
                crate::backstage::open_phone_menu(ui.ctx());
            }
            // The name gets what the icons on the right leave, and is cut short. Three icons are on
            // the right: Undo, Redo and Save, or in Read mode Edit Document, Next and Previous.
            let name_w = (ui.available_width() - 3.0 * ICON_BTN - 8.0).max(0.0);
            ui.add_sized(vec2(name_w, ICON_BTN), egui::Label::new(egui::RichText::new(title).font(medium(18.0)).color(m.on_surface)).truncate());
            ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                if app.session.view.read_mode {
                    // Reading: the page turns and Edit Document take the place of Undo and Redo.
                    if icon_button(ui, m, "printLayout", "Edit Document").clicked() {
                        run(app, "view.printLayout");
                    }
                    let (back, forward) = (app.canvas.scroll_offset.x > 0.5, app.canvas.scroll_offset.x + 0.5 < app.canvas.scroll_max.x);
                    ui.add_enabled_ui(forward, |ui| {
                        if icon_button(ui, m, "chevronRight", "Next Page").clicked() {
                            crate::canvas::turn_read_page(app, 1.0);
                        }
                    });
                    ui.add_enabled_ui(back, |ui| {
                        if icon_button(ui, m, "chevronLeft", "Previous Page").clicked() {
                            crate::canvas::turn_read_page(app, -1.0);
                        }
                    });
                } else {
                    let can_save = app.has_document() && crate::widgets::enabled(app, "file.save");
                    ui.add_enabled_ui(can_save, |ui| {
                        if icon_button(ui, m, "save", "Save").clicked() {
                            run(app, "file.save");
                        }
                    });
                    let (undo, redo) = (app.session.can_undo(), app.session.can_redo());
                    ui.add_enabled_ui(redo, |ui| {
                        if icon_button(ui, m, "redo", "Redo").clicked() {
                            run(app, "edit.redo");
                        }
                    });
                    ui.add_enabled_ui(undo, |ui| {
                        if icon_button(ui, m, "undo", "Undo").clicked() {
                            run(app, "edit.undo");
                        }
                    });
                }
            });
        });
    });
}

/// Dark theme is app wide on a phone: when the interface turns dark (the setting, or the phone's
/// dark theme with System), the page turns dark too (View › Switch Modes), and back to light with
/// it. Only a change of theme moves the page, so Switch Modes still works on its own.
pub fn follow_theme(app: &mut WordApp, ctx: &Context) {
    let dark = ctx.global_style().visuals.dark_mode;
    let id = egui::Id::unique("phone_theme_was_dark");
    let was = ctx.data(|d| d.get_temp::<bool>(id));
    ctx.data_mut(|d| d.insert_temp(id, dark));
    // The first phone frame counts as a change, so a dark start opens on a dark page.
    if was != Some(dark) && app.session.view.dark_mode != dark {
        let _ = app.run("view.darkMode", json!({"value": dark}));
    }
}

/// How long a status message stays on the phone. The desktop status bar keeps it for the same time.
const STATUS_MS: f64 = 6000.0;

/// The status message as a strip under the app bar. A phone has no status bar, so a notice (a
/// file that can't be opened, a save that fell back to the picker) would otherwise go unseen.
pub fn status_line(app: &WordApp, ui: &mut Ui) {
    let Some((msg, at)) = app.status_msg.as_ref() else { return };
    let age = crate::now_ms() - at;
    if !(0.0..STATUS_MS).contains(&age) {
        return;
    }
    let ctx = ui.ctx().clone();
    ctx.request_repaint_after(std::time::Duration::from_millis((STATUS_MS - age).max(0.0) as u64 + 50));
    let m = md(&ctx);
    let screen = ctx.content_rect();
    let width = (screen.width() - 2.0 * FLOAT_GAP).max(0.0);
    let pos = Pos2::new(screen.left() + FLOAT_GAP, screen.top() + app_bar_h(&ctx) + 8.0);
    egui::Area::new(egui::Id::unique("phone_status")).fixed_pos(pos).order(Order::Foreground).interactable(false).show(&ctx, |ui| {
        egui::Frame::NONE.fill(m.surface_high).corner_radius(CornerRadius::same(8)).shadow(elevation()).inner_margin(Margin::symmetric(12, 8)).show(
            ui,
            |ui| {
                ui.set_width((width - 24.0).max(0.0));
                ui.add(egui::Label::new(egui::RichText::new(msg.as_str()).font(regular(14.0)).color(m.on_surface)).wrap());
            },
        );
    });
}

/// The tabs of the menu. Draw has no commands yet, so it is left out. Table and Picture are last
/// and only listed while the caret is in a table, or a picture is selected (Word's contextual tabs).
const TABS: [&str; 8] = ["Home", "Insert", "Layout", "Review", "View", "Table", "Picture", "Draw"];
const TABLE_TAB: usize = 5;
const PICTURE_TAB: usize = 6;
const DRAW_TAB: usize = 7;

/// Which tabs the menu lists now: every tab but the contextual ones, then Table and Picture only
/// while their object is selected.
fn shown_tabs(app: &WordApp) -> [bool; 8] {
    [true, true, true, true, true, crate::ribbon::in_table_public(app), crate::ribbon::has_picture_selected(&app.session), true]
}

/// The rows of a tab: (label, command id). `ui.colors` is the colour dialog, run by [`run`].
pub(crate) fn rows(tab: usize) -> &'static [(&'static str, &'static str)] {
    match TABS.get(tab).copied() {
        Some("Home") => &[
            ("Paste", "edit.paste"),
            ("Highlight", "format.highlight"),
            ("Font Color", "ui.colors"),
            // The full Font and Paragraph dialogs; the font row above only picks a family or size.
            ("Font…", "ui.font"),
            ("Paragraph…", "ui.paragraph"),
            ("Clear Formatting", "format.clear"),
            ("Save", "file.save"),
            ("Repeat", "edit.repeat"),
        ],
        Some("Insert") => &[
            ("Blank Page", "insert.blankPage"),
            ("Table", "insert.table"),
            ("Picture", "insert.picture"),
            ("Shape", "insert.shape"),
            ("Text Box", "insert.textBox"),
            ("Comment", "review.newComment"),
            ("Header & Footer", "insert.header"),
            ("Page Number", "insert.pageNumber"),
            ("Equation", "insert.equation"),
            ("Footnote", "references.footnote"),
            ("Endnote", "references.endnote"),
        ],
        Some("Table") => &[
            ("Insert Row Above", "table.insertRowAbove"),
            ("Insert Row Below", "table.insertRowBelow"),
            ("Insert Column Left", "table.insertColumnLeft"),
            ("Insert Column Right", "table.insertColumnRight"),
            ("Delete Rows", "table.deleteRow"),
            ("Delete Columns", "table.deleteColumn"),
            ("Delete Table", "table.deleteTable"),
            ("Merge Cells", "table.merge"),
            ("Split Cells", "table.split"),
            ("AutoFit Contents", "table.autofitContents"),
            ("AutoFit Window", "table.autofitWindow"),
            ("Distribute Rows", "table.distributeRows"),
            ("Distribute Columns", "table.distributeColumns"),
            ("All Borders", "table.allBorders"),
            ("No Borders", "table.noBorders"),
            ("Outside Borders", "table.outsideBorders"),
            ("Inside Borders", "table.insideBorders"),
            ("Grid Table Style", "table.styleGrid"),
            ("Plain Table Style", "table.stylePlain"),
            ("Table Properties", "table.properties"),
        ],
        Some("Picture") => &[
            ("Size", "picture.size"),
            ("Crop", "ui.crop"),
            ("Rotate Right", "arrange.rotate.right"),
            ("Rotate Left", "arrange.rotate.left"),
            ("Flip Horizontal", "arrange.flipH"),
            ("Flip Vertical", "arrange.flipV"),
            ("Reset Picture", "picture.reset"),
            ("Delete Picture", "text.delete"),
            ("Style: Simple Frame", "picture.style.simpleFrame"),
            ("Style: Shadow", "picture.style.shadow"),
            ("Style: Rounded", "picture.style.rounded"),
            ("Effect: Blur", "picture.effects.blur"),
            ("Effect: Invert", "picture.effects.invert"),
            ("Effect: None", "picture.effects.none"),
            ("Brighter", "picture.corrections.brighter"),
            ("Darker", "picture.corrections.darker"),
            ("Higher Contrast", "picture.corrections.contrast"),
        ],
        Some("Layout") => &[
            ("Margins", "layout.margins"),
            ("Orientation", "layout.orientation"),
            ("Size", "layout.size"),
            ("Columns", "layout.columns"),
            ("Breaks", "layout.break"),
        ],
        Some("Review") => &[
            ("Spelling & Grammar", "review.spelling"),
            ("Word Count", "review.wordCount"),
            ("Track Changes", "review.trackChanges"),
            ("Next Change", "review.nextChange"),
            ("Previous Change", "review.previousChange"),
            ("Accept All Changes", "review.acceptAll"),
            ("Reject All Changes", "review.rejectAll"),
            ("Accept Change", "review.accept"),
            ("Reject Change", "review.reject"),
            ("New Comment", "review.newComment"),
            ("Show Comments", "review.comments"),
            ("Next Comment", "review.nextComment"),
            ("Previous Comment", "review.previousComment"),
            ("Read Aloud", "review.readAloud"),
        ],
        Some("Draw") => &[
            ("Pen", "draw.pen"),
            ("Highlighter", "draw.highlighter"),
            ("Eraser", "draw.eraser"),
            ("Lasso Select", "draw.lasso"),
            ("Done", "draw.select"),
        ],
        Some("View") => &[
            ("Edit view", "view.webLayout"),
            ("Print view", "phone.printView"),
            ("Zoom in", "view.zoomIn"),
            ("One Page", "view.onePage"),
            ("Multiple Pages", "view.multiplePages"),
            ("Page Width", "view.pageWidth"),
            ("Draft", "view.draft"),
            ("Formatting Marks", "view.marks"),
            ("Dark Mode", "view.darkMode"),
            ("Read mode", "view.readMode"),
        ],
        _ => &[],
    }
}

/// Runs a command from the phone chrome. The page keeps the keyboard: a toolbar press hands the
/// focus back to the page, so the keyboard stays up while the user types.
fn run(app: &mut WordApp, id: &str) {
    app.canvas.want_focus = true;
    let _ = match id {
        "ui.colors" => app.run("ui.dialog", json!({"name": "colors"})),
        // Table: Insert Table asks for the rows and columns, as Word's sheet does.
        "insert.table" => app.run("ui.dialog", json!({"name": "insertTable"})),
        "table.autofitContents" => app.run("table.autofit", json!({"mode": "contents"})),
        "table.autofitWindow" => app.run("table.autofit", json!({"mode": "window"})),
        "table.allBorders" => app.run("table.borders", json!({"kind": "all"})),
        "table.noBorders" => app.run("table.borders", json!({"kind": "none"})),
        "table.outsideBorders" => app.run("table.borders", json!({"kind": "outside"})),
        "table.insideBorders" => app.run("table.borders", json!({"kind": "inside"})),
        "table.styleGrid" => app.run("table.style", json!({"style": "TableGrid"})),
        "table.stylePlain" => app.run("table.style", json!({"style": "TableNormal"})),
        "arrange.rotate.right" => app.run("arrange.rotate", json!({"direction": "right"})),
        "arrange.rotate.left" => app.run("arrange.rotate", json!({"direction": "left"})),
        "arrange.flipH" => app.run("arrange.rotate", json!({"direction": "flipHorizontal"})),
        "arrange.flipV" => app.run("arrange.rotate", json!({"direction": "flipVertical"})),
        // Picture presets: a frame style, an effect, or a brightness or contrast step.
        "picture.style.simpleFrame" => app.run("picture.style", json!({"style": "simpleFrame"})),
        "picture.style.shadow" => app.run("picture.style", json!({"style": "shadow"})),
        "picture.style.rounded" => app.run("picture.style", json!({"style": "rounded"})),
        "picture.effects.blur" => app.run("picture.effects", json!({"effect": "blur"})),
        "picture.effects.invert" => app.run("picture.effects", json!({"effect": "invert"})),
        "picture.effects.none" => app.run("picture.effects", json!({"effect": "none"})),
        "picture.corrections.brighter" => app.run("picture.corrections", json!({"brightness": 20})),
        "picture.corrections.darker" => app.run("picture.corrections", json!({"brightness": -20})),
        "picture.corrections.contrast" => app.run("picture.corrections", json!({"contrast": 20})),
        // Print view: the pages, fitted to the screen's width so each page fits without sideways scrolling.
        "phone.printView" => {
            let _ = app.run("view.printLayout", json!({}));
            app.run("view.zoom", json!({"value": "pageWidth"}))
        }
        // Word Count is a dialog; the command itself only returns the numbers.
        "review.wordCount" => app.run("ui.dialog", json!({"name": "wordCount"})),
        "ui.font" => app.run("ui.dialog", json!({"name": "font"})),
        "ui.paragraph" => app.run("ui.dialog", json!({"name": "paragraph"})),
        _ => app.run(id, Value::Object(Default::default())),
    };
}

/// The menu's open tab, or `None` while it is closed. Kept in egui's memory, so it lasts the
/// session without a field on `WordApp`.
fn menu_tab(ctx: &Context) -> Option<usize> {
    ctx.data(|d| d.get_temp::<Option<usize>>(menu_id())).flatten()
}

fn set_menu(ctx: &Context, tab: Option<usize>) {
    ctx.data_mut(|d| d.insert_temp(menu_id(), tab));
}

/// Whether the bottom sheet is open. Its panel sits on the background layer, so a tap on it must not
/// count as a tap on the page's chrome (that would hand the keyboard to the page).
pub fn sheet_open(ctx: &Context) -> bool {
    menu_tab(ctx).is_some()
}

fn menu_id() -> egui::Id {
    egui::Id::unique("phone_menu_tab")
}

/// Where the open tab sheet's panel was drawn last. It lets a press outside it be told apart.
pub(super) fn sheet_rect_id() -> egui::Id {
    egui::Id::unique("phone_menu_rect")
}

/// Where the open sheet was drawn last frame.
#[cfg(test)]
pub(crate) fn sheet_rect(ctx: &Context) -> Option<Rect> {
    ctx.data(|d| d.get_temp::<Rect>(sheet_rect_id()))
}

/// Whether a phone menu owns the pointer this frame. An open sheet takes its own area, and a press
/// outside it closes the sheet. A press outside the selection menu (`outside_selection_menu`, with
/// that menu open) closes only the menu, and keeps the selection. Either way the page gets none of
/// the gesture (no caret, no selection, no scroll) until the pointer is released.
pub(crate) fn take_pointer(ctx: &Context, selection_menu_open: bool, outside_selection_menu: bool) -> bool {
    let (down, pressed, pos) = ctx.input(|i| (i.pointer.primary_down(), i.pointer.primary_pressed(), i.pointer.latest_pos()));
    let gesture = egui::Id::unique("phone_gesture_taken");
    if !down {
        ctx.data_mut(|d| d.remove::<bool>(gesture));
        return false;
    }
    // A press on the Tiles style's tab bar is the tab bar's alone: the page under it gets nothing.
    if pressed && tiles::on_tab_bar(ctx, pos) {
        ctx.data_mut(|d| d.insert_temp(gesture, true));
        return true;
    }
    if pressed {
        let rect = ctx.data(|d| d.get_temp::<Rect>(sheet_rect_id()));
        let outside_sheet = sheet_open(ctx) && !tiles::on_tab_bar(ctx, pos) && matches!((pos, rect), (Some(p), Some(r)) if !r.contains(p));
        if outside_sheet || (selection_menu_open && outside_selection_menu) {
            set_menu(ctx, None);
            ctx.data_mut(|d| d.insert_temp(gesture, true));
            return true;
        }
    }
    sheet_open(ctx) || ctx.data(|d| d.get_temp::<bool>(gesture)).unwrap_or(false)
}

/// Opens the menu on a tab, and takes the keyboard away from the page: the menu and the keyboard
/// never show together.
pub(crate) fn open_menu(app: &mut WordApp, ctx: &Context, tab: usize) {
    app.canvas.want_focus = false;
    app.canvas.focused = false;
    set_menu(ctx, Some(tab));
    // The keyboard takes a few frames to go; keep drawing until it has.
    ctx.request_repaint();
}

/// Whether the on-screen keyboard has just come up (it was down on the last frame).
fn keyboard_rising(ctx: &Context) -> bool {
    let up = keyboard_up_now(ctx);
    let id = egui::Id::unique("phone_keyboard_was_up");
    let was_up = ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    ctx.data_mut(|d| d.insert_temp(id, up));
    up && !was_up
}

/// Whether the on-screen keyboard is up: the window has shrunk well below the tallest it has been.
fn keyboard_up_now(ctx: &Context) -> bool {
    let h = ctx.content_rect().height();
    let id = egui::Id::unique("phone_tallest_height");
    let tallest = ctx.data_mut(|d| {
        let m = d.get_temp::<f32>(id).unwrap_or(0.0).max(h);
        d.insert_temp(id, m);
        m
    });
    h < tallest * 0.75
}

/// The shadow the floating toolbar and the sheet cast: Material's elevation level 2.
fn elevation() -> egui::Shadow {
    egui::Shadow { offset: [0, 4], blur: 16, spread: 0, color: Color32::from_black_alpha(60) }
}

/// Height of the floating bar: the 48 pt buttons and its padding.
const PILL_H: f32 = ICON_BTN + 8.0;
/// Corner radius of the floating bar: a pill.
const PILL_R: u8 = (PILL_H / 2.0) as u8;

/// Space the floating bar takes from the bottom of the view: the page keeps the caret above it.
pub fn bar_clearance(ctx: &Context, read_mode: bool) -> f32 {
    // The Tiles style's tab bar is a panel: the page already ends above it.
    let tab_bar = ctx.data(|d| d.get_temp::<bool>(tiles_style_id())).unwrap_or(false) && !keyboard_up_now(ctx);
    if read_mode || pill_hidden(ctx) || tab_bar { 0.0 } else { PILL_H + FLOAT_GAP }
}

/// Whether the Tiles style drew the bottom of the screen last frame (it has no floating bar).
fn tiles_style_id() -> egui::Id {
    egui::Id::unique("phone_tiles_style")
}

/// A phone turned sideways with the keyboard up has a band too short for the floating bar: the bar
/// steps aside (the caret stays visible) until the keyboard closes.
pub fn pill_hidden(ctx: &Context) -> bool {
    keyboard_up_now(ctx) && ctx.content_rect().height() < 300.0
}

/// Where the floating bar goes: docked at the bottom of the visible area, which is the top of the
/// keyboard while it is up. It never sits under the app bar.
fn bar_top(ctx: &Context) -> f32 {
    let screen = ctx.content_rect();
    (screen.bottom() - FLOAT_GAP - PILL_H).max(screen.top() + app_bar_h(ctx))
}

/// The floating toolbar: formats, lists, insert and undo in groups, scrolled sideways when they
/// do not fit (centred when they do), with ⋮ at the right end. It sits at the bottom of the view, and
/// the bottom sheet takes its place when ⋮ opens it. The pill steps aside while a context menu
/// is open.
pub fn bottom_bar(app: &mut WordApp, ui: &mut Ui) {
    let m = md(ui.ctx());
    let ctx = ui.ctx().clone();
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        back_step(&ctx);
    }
    // Read mode is for reading: the formatting bar stays away, and the top bar keeps the Read buttons.
    if app.session.view.read_mode {
        set_menu(&ctx, None);
        return;
    }
    if pill_hidden(&ctx) {
        // Keep the keyboard tracking current while the bar is out of the way.
        if keyboard_rising(&ctx) {
            set_menu(&ctx, None);
        }
        return;
    }
    if tap_into_comment(app, &ctx) {
        set_menu(&ctx, Some(3));
        set_sub(&ctx, Some(Sub::Comments));
    }
    // The keyboard coming up closes the menu: the two never show together. The comment field is the
    // exception: its keyboard is what the sheet is for.
    // All tools' Search and forms type too.
    let typing = matches!(sub(&ctx), Some(Sub::CommentInput)) || menu_tab(&ctx) == Some(tools::TOOLS);
    let open = if keyboard_rising(&ctx) && !typing {
        set_menu(&ctx, None);
        None
    } else {
        // A contextual tab goes away with its object (the table, the picture): fall back to Home.
        let shown = shown_tabs(app);
        menu_tab(&ctx).map(|t| if t == tiles::MORE || t == tools::TOOLS || shown.get(t).copied().unwrap_or(false) { t } else { 0 })
    };
    ctx.data_mut(|d| d.insert_temp(tiles_style_id(), !app.ui.phone_list_style));
    // All tools takes the bottom of the screen in either style, above the keyboard while it types.
    if open == Some(tools::TOOLS) {
        return tiles::tools_sheet(app, ui);
    }
    // The Tiles style (the default): the tab bar and its tile sheets, while the keyboard is down.
    // While the user types, the floating bar below is the keyboard bar.
    if !app.ui.phone_list_style && !keyboard_up_now(&ctx) {
        if app.canvas.context_menu_open && menu_tab(&ctx).is_none() {
            return;
        }
        return tiles::bottom(app, ui, open);
    }
    // With the menu open it takes the bottom of the screen, and the toolbar hides. More is a
    // Tiles sheet: the List style shows Home in its place.
    if let Some(tab) = open.map(|t| if t == tiles::MORE { 0 } else { t }) {
        return menu(app, ui, tab);
    }
    if app.canvas.context_menu_open {
        return;
    }
    // The Tiles style's keyboard bar (it shows only while the keyboard is up): full width, docked
    // on the keyboard, with Hide Keyboard at its right end. The List style keeps the floating pill.
    let keyboard_bar = !app.ui.phone_list_style;
    let screen = ctx.content_rect();
    let (width, pos) = if keyboard_bar {
        (screen.width(), Pos2::new(screen.left(), (screen.bottom() - PILL_H).max(screen.top() + app_bar_h(&ctx))))
    } else {
        ((screen.width() - 2.0 * FLOAT_GAP).max(0.0), Pos2::new(screen.left() + FLOAT_GAP, bar_top(&ctx)))
    };
    let (radius, shadow, fill) =
        if keyboard_bar { (CornerRadius::ZERO, egui::Shadow::NONE, m.surface) } else { (CornerRadius::same(PILL_R), elevation(), m.surface_high) };
    egui::Area::new(egui::Id::unique("phone_quick_bar")).fixed_pos(pos).order(Order::Foreground).show(&ctx, |ui| {
        egui::Frame::NONE.fill(fill).corner_radius(radius).shadow(shadow).inner_margin(Margin::symmetric(8, 4)).show(ui, |ui| {
            if keyboard_bar {
                let top = ui.max_rect().top() - 4.0;
                ui.painter().hline(pos.x..=pos.x + width, top, egui::Stroke::new(1.0, m.outline_variant));
            }
            ui.set_width((width - 16.0).max(0.0));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let middle = (width - 16.0 - ICON_BTN - 8.0).max(ICON_BTN);
                // Centred when the groups fit: the last frame's width says how far to indent.
                let used_id = egui::Id::unique("phone_bar_used");
                let used = ctx.data(|d| d.get_temp::<f32>(used_id)).unwrap_or(0.0);
                egui::ScrollArea::horizontal()
                    .id_salt("quick_bar_items")
                    .max_width(middle)
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            ui.add_space(((middle - used) / 2.0).max(0.0));
                            let start = ui.cursor().left();
                            for (icon, label, id) in [
                                ("bold", "Bold", "format.bold"),
                                ("italic", "Italic", "format.italic"),
                                ("underline", "Underline", "format.underline"),
                            ] {
                                if icon_button(ui, m, icon, label).clicked() {
                                    run(app, id);
                                }
                            }
                            if icon_button(ui, m, "highlight", "Highlight").clicked() {
                                run(app, "format.highlight");
                            }
                            if icon_button(ui, m, "fontcolor", "Font Color").clicked() {
                                run(app, "ui.colors");
                            }
                            divider(ui, m);
                            for (icon, label, id) in [
                                ("bullets", "Bullets", "para.bullets"),
                                ("numbering", "Numbering", "para.numbering"),
                                ("outdent", "Decrease Indent", "para.outdent"),
                                ("indentLeft", "Increase Indent", "para.indent"),
                            ] {
                                if icon_button(ui, m, icon, label).clicked() {
                                    run(app, id);
                                }
                            }
                            divider(ui, m);
                            if icon_button(ui, m, "comment", "New Comment").clicked() {
                                set_menu(&ctx, Some(1));
                                comment_field(&ctx, CommentTarget::New);
                            }
                            if icon_button(ui, m, "link", "Link").clicked() {
                                let _ = app.run("ui.dialog", json!({"name": "link"}));
                            }
                            if icon_button(ui, m, "picture", "Picture").clicked() {
                                run(app, "insert.picture");
                            }
                            if icon_button(ui, m, "table", "Table").clicked() {
                                run(app, "insert.table");
                            }
                            divider(ui, m);
                            if icon_button(ui, m, "undo", "Undo").clicked() {
                                run(app, "edit.undo");
                            }
                            let used = ui.cursor().left() - start;
                            ctx.data_mut(|d| d.insert_temp(used_id, used));
                        });
                    });
                divider(ui, m);
                if keyboard_bar {
                    // Fixed at the right: Hide Keyboard hands the focus back, and the tab bar returns.
                    if icon_button(ui, m, "chevronDown", "Hide Keyboard").clicked() {
                        app.canvas.want_focus = false;
                        app.canvas.focused = false;
                        ctx.request_repaint();
                    }
                } else if icon_button(ui, m, "more", "More").clicked() {
                    // Fixed at the right: ⋮ opens the menu.
                    open_menu(app, &ctx, 0);
                }
            });
        });
    });
}

/// Whether Android Back has a phone sheet page, sheet or menu to close.
pub fn can_go_back(ctx: &Context) -> bool {
    sub(ctx).is_some() || menu_tab(ctx).is_some()
}

/// Escape or Back: closes the innermost open part of the sheet (its page first, then the sheet).
pub fn back_step(ctx: &Context) {
    if menu_tab(ctx) == Some(tools::TOOLS) {
        tools::back(ctx);
    } else if sub(ctx).is_some() {
        sub_back(ctx);
    } else {
        set_menu(ctx, None);
    }
}

/// Opens the phone selection menu at its top list (not in More).
pub fn reset_context_more(ctx: &Context) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("phone_ctx_more"), false));
}

/// The selection menu on a phone (`canvas::context_menu`): for a misspelt word a strip of
/// suggestions with Ignore All and Add to Dictionary, then Cut, Copy, Paste, Select All and New
/// Comment, and More for the rarer paste and format items, with a back arrow to return.
pub fn context_menu(app: &mut WordApp, ui: &mut Ui) {
    let m = md(ui.ctx());
    let ctx = ui.ctx().clone();
    let more_id = egui::Id::unique("phone_ctx_more");
    let in_more = ctx.data(|d| d.get_temp::<bool>(more_id)).unwrap_or(false);
    ui.set_width(260.0);
    // No gap between rows: the 48 pt rows alone set the pitch.
    ui.spacing_mut().item_spacing.y = 0.0;
    if in_more {
        if list_row(ui, m, crate::tl!("Back"), "chevronLeft", false).clicked() {
            ctx.data_mut(|d| d.insert_temp(more_id, false));
        }
        if list_row(ui, m, crate::tl!("New Comment"), "comment", false).clicked() {
            set_menu(&ctx, Some(3));
            comment_field(&ctx, CommentTarget::New);
            ui.close();
        }
        // The contextual sheet for the object under the selection: a table or a picture.
        let shown = shown_tabs(app);
        for (tab, label, icon) in [(TABLE_TAB, "Table…", "table"), (PICTURE_TAB, "Picture…", "picture")] {
            if shown.get(tab).copied().unwrap_or(false) && list_row(ui, m, crate::tl!(label), icon, true).clicked() {
                open_menu(app, &ctx, tab);
                ui.close();
            }
        }
        for (label, icon, id, params) in [
            ("Keep Text Only", "paste", "edit.pasteText", json!({})),
            ("Merge Formatting", "paste", "edit.pasteMerge", json!({})),
            ("Paste Special…", "paste", "edit.pasteSpecial", json!({})),
            ("Font…", "fontdialog", "ui.dialog", json!({"name": "font"})),
            ("Paragraph…", "lineSpacing", "ui.dialog", json!({"name": "paragraph"})),
            ("Link…", "link", "ui.dialog", json!({"name": "link"})),
        ] {
            if list_row(ui, m, crate::tl!(label), icon, false).clicked() {
                let _ = app.run(id, params);
                ui.close();
            }
        }
        return;
    }
    if let Some(issue) = app.canvas.context_issue.clone().filter(|i| i.get("kind").and_then(|k| k.as_str()) == Some("spelling")) {
        let sugg: Vec<String> = issue
            .get("suggestions")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
            .unwrap_or_default();
        egui::ScrollArea::horizontal().id_salt("ctx_suggestions").auto_shrink([false, true]).show(ui, |ui| {
            ui.horizontal(|ui| {
                for sgt in sugg.iter().take(3) {
                    if ui.button(egui::RichText::new(sgt).strong()).clicked() {
                        apply_suggestion(app, &issue, sgt);
                        ui.close();
                    }
                }
                if ui.button(crate::tl!("Ignore All").to_string()).clicked() {
                    let _ = app.run("review.ignoreAll", json!({}));
                    ui.close();
                }
                if ui.button(crate::tl!("Add").to_string()).clicked() {
                    let _ = app.run("review.addToDictionary", json!({}));
                    ui.close();
                }
            });
        });
        ui.separator();
    }
    let selected = !app.session.sel.is_collapsed();
    for (label, icon, id) in
        [("Cut", "cut", "edit.cut"), ("Copy", "copy", "edit.copy"), ("Paste", "paste", "edit.paste"), ("Select All", "select", "select.all")]
    {
        let on = crate::widgets::enabled(app, id) && (selected || !matches!(id, "edit.cut" | "edit.copy"));
        ui.add_enabled_ui(on, |ui| {
            if list_row(ui, m, crate::tl!(label), icon, false).clicked() {
                let _ = app.run(id, json!({}));
                ui.close();
            }
        });
    }
    if list_row(ui, m, crate::tl!("New Comment"), "comment", false).clicked() {
        set_menu(&ctx, Some(3));
        comment_field(&ctx, CommentTarget::New);
        ui.close();
    }
    if list_row(ui, m, crate::tl!("More"), "more", true).clicked() {
        ctx.data_mut(|d| d.insert_temp(more_id, true));
    }
}

/// Runs a tab row's command, or opens its sheet or swatch grid. The text rows and the icon bar both
/// go through here, so an icon does what its row does.
fn pick_row(app: &mut WordApp, ctx: &Context, id: &str) {
    // Highlight and Font Color open their swatch grids, not the last colour.
    match id {
        "format.highlight" => set_sub(ctx, Some(Sub::Highlight)),
        "ui.colors" => set_sub(ctx, Some(Sub::Colour)),
        "layout.margins" => set_sub(ctx, Some(Sub::Margins)),
        "layout.orientation" => set_sub(ctx, Some(Sub::Orientation)),
        "layout.size" => set_sub(ctx, Some(Sub::PaperSize)),
        "layout.columns" => set_sub(ctx, Some(Sub::Columns)),
        "layout.break" => set_sub(ctx, Some(Sub::Breaks)),
        "review.comments" => set_sub(ctx, Some(Sub::Comments)),
        "phone.lineSpacing" => set_sub(ctx, Some(Sub::LineSpacing)),
        "phone.styles" => set_sub(ctx, Some(Sub::Styles)),
        "review.newComment" => comment_field(ctx, CommentTarget::New),
        _ => run(app, id),
    }
    // A menu row keeps the keyboard down: the menu is open.
    app.canvas.want_focus = false;
}

/// One icon button of a compact bar: (icon, tooltip and name, the row's command id).
type BarButton = (&'static str, &'static str, &'static str);

/// Table's icon bar (phone option `WordApp::compact_tab_bars`): the insert, delete, merge and split
/// commands, in rows of four.
const TABLE_BAR: [BarButton; 8] = [
    ("insertAbove", "Insert Row Above", "table.insertRowAbove"),
    ("insertBelow", "Insert Row Below", "table.insertRowBelow"),
    ("insertLeft", "Insert Column Left", "table.insertColumnLeft"),
    ("insertRight", "Insert Column Right", "table.insertColumnRight"),
    ("deleteRow", "Delete Rows", "table.deleteRow"),
    ("deleteColumn", "Delete Columns", "table.deleteColumn"),
    ("merge", "Merge Cells", "table.merge"),
    ("splitCells", "Split Cells", "table.split"),
];

/// Layout's icon bar: the page setup commands that have icons (Size stays in the list).
const LAYOUT_BAR: [BarButton; 4] = [
    ("margins", "Margins", "layout.margins"),
    ("orientation", "Orientation", "layout.orientation"),
    ("columns", "Columns", "layout.columns"),
    ("breaks", "Breaks", "layout.break"),
];

/// Picture's icon bar: size, crop, rotate, flip, reset and delete, two rows of four.
const PICTURE_BAR: [BarButton; 8] = [
    ("size", "Size", "picture.size"),
    ("crop", "Crop", "ui.crop"),
    ("rotateRight", "Rotate Right", "arrange.rotate.right"),
    ("rotateLeft", "Rotate Left", "arrange.rotate.left"),
    ("flipH", "Flip Horizontal", "arrange.flipH"),
    ("flipV", "Flip Vertical", "arrange.flipV"),
    ("resetGraphic", "Reset Picture", "picture.reset"),
    ("trash", "Delete Picture", "text.delete"),
];

/// The icon bar a tab shows: none unless the compact tab bars are on.
fn compact_bar(on: bool, tab: usize) -> &'static [BarButton] {
    if !on {
        return &[];
    }
    match TABS.get(tab).copied() {
        Some("Table") => &TABLE_BAR,
        Some("Layout") => &LAYOUT_BAR,
        Some("Picture") => &PICTURE_BAR,
        _ => &[],
    }
}

/// Icon buttons to a row of a compact bar.
const BAR_COLUMNS: usize = 4;

/// The icon bar at the top of a tab sheet: 48 pt icon buttons, four to a row across the sheet's
/// full width. Each button sits in the middle of its quarter of the width.
fn compact_tab_bar(app: &mut WordApp, ui: &mut Ui, m: Md, ctx: &Context, bar: &[BarButton]) {
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    let gap = (ui.available_width() / BAR_COLUMNS as f32 - ICON_BTN) / 2.0;
    for row in bar.chunks(BAR_COLUMNS) {
        ui.horizontal(|ui| {
            for (icon, label, id) in row {
                ui.add_space(gap);
                if icon_button(ui, m, icon, label).clicked() {
                    pick_row(app, ctx, id);
                }
                ui.add_space(gap);
            }
        });
    }
}

/// Phone option (`UiState::compact_selection_menu`, on by default): the selection menu as one row of 48 pt icon
/// buttons (Cut, Copy, Paste, Select All, New Comment, More), each named by its tooltip. More opens
/// the list's More page, and a misspelt word keeps the list, which carries its suggestions.
pub fn compact_context_menu(app: &mut WordApp, ui: &mut Ui) {
    let m = md(ui.ctx());
    let ctx = ui.ctx().clone();
    let more_id = egui::Id::unique("phone_ctx_more");
    let in_more = ctx.data(|d| d.get_temp::<bool>(more_id)).unwrap_or(false);
    let spelling = app.canvas.context_issue.as_ref().is_some_and(|i| i.get("kind").and_then(|k| k.as_str()) == Some("spelling"));
    if in_more || spelling {
        return context_menu(app, ui);
    }
    let selected = !app.session.sel.is_collapsed();
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    // The selection bar (plan 1.11): four actions and More, each an icon over its label, 72 pt wide.
    ui.horizontal(|ui| {
        for (icon, label, id) in
            [("cut", "Cut", "edit.cut"), ("copy", "Copy", "edit.copy"), ("paste", "Paste", "edit.paste"), ("select", "Select All", "select.all")]
        {
            let on = crate::widgets::enabled(app, id) && (selected || !matches!(id, "edit.cut" | "edit.copy"));
            if bar_button(ui, m, icon, label, label, on).clicked() {
                let _ = app.run(id, json!({}));
                ui.close();
            }
        }
        if bar_button(ui, m, "more", "More", "More actions", true).clicked() {
            ctx.data_mut(|d| d.insert_temp(more_id, true));
        }
    });
}

/// Replaces the misspelt word that `issue` (from `review.suggestions`) names with `text`: the word
/// itself is selected first, so the change lands on it even if the caret moved since.
pub(crate) fn apply_suggestion(app: &mut WordApp, issue: &Value, text: &str) {
    let parse = |k: &str| issue.get(k).and_then(wordcraft_engine::cmd::parse_pos);
    if let (Some(a), Some(b)) = (parse("start"), parse("end")) {
        app.session.sel = wordcraft_engine::Selection { anchor: a, focus: b };
    }
    let _ = app.run("review.applySuggestion", json!({"text": text}));
}

/// The selection bar's button size: 72 pt wide, 64 pt tall.
const SELECT_W: f32 = 72.0;
const SELECT_H: f32 = 64.0;

/// One button of the selection bar: the icon over its label (`name` is the accessible name).
fn bar_button(ui: &mut Ui, m: Md, icon: &str, label: &str, name: &str, enabled: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(SELECT_W, SELECT_H), if enabled { Sense::click() } else { Sense::hover() });
    let name = crate::tl!(name).to_string();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name.clone()));
    if enabled && resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(r.shrink(2.0), CornerRadius::same(12), m.outline_variant);
    }
    let ink = if enabled { m.on_surface } else { m.on_surface_variant.gamma_multiply(0.45) };
    icons::paint(ui.painter(), Rect::from_center_size(Pos2::new(r.center().x, r.top() + 22.0), vec2(24.0, 24.0)), icon, ink, m.primary);
    ui.painter().text(Pos2::new(r.center().x, r.bottom() - 14.0), Align2::CENTER_CENTER, crate::tl!(label), regular(12.0), ink);
    resp
}

/// A thin vertical rule between groups of toolbar controls.
fn divider(ui: &mut Ui, m: Md) {
    let (r, _) = ui.allocate_exact_size(vec2(1.0, 24.0), Sense::hover());
    ui.painter().vline(r.center().x, r.y_range(), egui::Stroke::new(1.0, m.outline_variant));
}

/// The bottom sheet: a drag handle, the tabs (the selected one underlined in the primary colour),
/// Close, and the tab's rows as list items. It replaces the toolbar while it is open.
fn menu(app: &mut WordApp, ui: &mut Ui, tab: usize) {
    let m = md(ui.ctx());
    let ctx = ui.ctx().clone();
    // The sheet takes the input: while it is open the page must not hold focus, or a tap on a row
    // reaches the page's text input, raises the keyboard, and keyboard_rising closes the sheet.
    app.canvas.want_focus = false;
    app.canvas.focused = false;
    let height = (ctx.content_rect().height() * 0.55).clamp(300.0, 520.0);
    // Flat top edge: the rounded corners showed dark wedges on the device, so the sheet is square.
    let top_only = CornerRadius::ZERO;
    let panel = Panel::bottom("phone_menu")
        .exact_size(height)
        .frame(egui::Frame::NONE.fill(m.surface_low).corner_radius(top_only).shadow(elevation()).inner_margin(Margin::symmetric(16, 0)))
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                let (handle, _) = ui.allocate_exact_size(vec2(32.0, 4.0), Sense::hover());
                ui.painter().rect_filled(handle, CornerRadius::same(2), m.outline);
            });
            if let Some(s) = sub(&ctx) {
                return format_page(app, ui, m, &ctx, s);
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                tab_dropdown(ui, m, &ctx, tab, shown_tabs(app));
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if text_button(ui, m, crate::tl!("Close"), m.primary, 48.0).clicked() {
                        set_menu(&ctx, None);
                    }
                    // Undo and Redo are in the top bar; Search lives here (and in the Tiles style's More).
                    if icon_button(ui, m, "find", "Search").clicked() {
                        set_menu(&ctx, None);
                        let _ = app.run("ui.dialog", json!({"name": "commands"}));
                    }
                });
            });
            // The character row is Home's alone; the other tabs show their own rows.
            if tab == 0 {
                font_row(app, ui, m, &ctx);
            }
            ui.add_space(8.0);
            egui::ScrollArea::vertical().show(ui, |ui| {
                // The icon bar, when it is on, stands for its rows: those rows are not repeated below.
                let bar = compact_bar(app.compact_tab_bars, tab);
                if !bar.is_empty() {
                    compact_tab_bar(app, ui, m, &ctx, bar);
                    ui.add_space(8.0);
                }
                for (label, id) in rows(tab).iter().filter(|(_, id)| !bar.iter().any(|b| b.2 == *id)) {
                    if list_row(ui, m, label, row_icon(id), row_chevron(id)).clicked() {
                        pick_row(app, &ctx, id);
                    }
                }
                if tab == TABLE_TAB {
                    ui.add_space(8.0);
                    tile_section(ui, m, crate::tl!("Cell Alignment"));
                    align_tiles(app, ui, m);
                    ui.add_space(8.0);
                    tile_section(ui, m, crate::tl!("Shading"));
                    shading_swatches(app, ui, m);
                }
                if tab == PICTURE_TAB {
                    picture_controls(app, ui, m);
                }
                if tab == DRAW_TAB {
                    draw_controls(app, ui, m);
                }
            });
        });
    ctx.data_mut(|d| d.insert_temp(sheet_rect_id(), panel.response.rect));
}

/// Home's font row: the font name and size stepper, then the character formats.
fn font_row(app: &mut WordApp, ui: &mut Ui, m: Md, ctx: &Context) {
    // The font row, always here (no selection needed): the font name and the size stepper
    // in a fixed row, then the character formats, which scroll sideways.
    font_name_row(app, ui, m, ctx);
    font_formats_row(app, ui, m, ctx);
}

/// The font name (it opens the font list) and the size stepper (its number opens the size list).
fn font_name_row(app: &mut WordApp, ui: &mut Ui, m: Md, ctx: &Context) {
    let st: Value = app.session.run("format.state", &json!({})).unwrap_or_default();
    let font = st.get("font").and_then(Value::as_str).unwrap_or("Font").to_string();
    let cur = st.get("size").and_then(Value::as_f64).unwrap_or(12.0) as f32;
    let size = if cur.fract() == 0.0 { format!("{cur:.0}") } else { format!("{cur}") };
    ui.horizontal(|ui| {
        if text_button(ui, m, &font, m.on_surface, 170.0).clicked() {
            set_sub(ctx, Some(Sub::Font));
        }
        if text_button(ui, m, "−", m.primary, 44.0).clicked()
            && let Some(x) = wordcraft_engine::cmd::format::SIZES.iter().rev().copied().find(|x| *x < cur)
        {
            let _ = app.run("format.size", json!({"size": x}));
        }
        if text_button(ui, m, &size, m.on_surface_variant, 56.0).clicked() {
            set_sub(ctx, Some(Sub::Size));
        }
        if text_button(ui, m, "+", m.primary, 44.0).clicked()
            && let Some(x) = wordcraft_engine::cmd::format::SIZES.iter().copied().find(|x| *x > cur)
        {
            let _ = app.run("format.size", json!({"size": x}));
        }
    });
}

/// The character formats in a row that scrolls sideways (the List style's Home sheet).
fn font_formats_row(app: &mut WordApp, ui: &mut Ui, m: Md, ctx: &Context) {
    egui::ScrollArea::horizontal().id_salt("phone_font_row").scroll_source(egui::scroll_area::ScrollSource::ALL).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (icon, label, id) in [
                ("bold", "Bold", "format.bold"),
                ("italic", "Italic", "format.italic"),
                ("underline", "Underline", "format.underline"),
                ("strike", "Strikethrough", "format.strikethrough"),
                ("subscript", "Subscript", "format.subscript"),
                ("superscript", "Superscript", "format.superscript"),
                ("clear", "Clear Formatting", "format.clear"),
            ] {
                if icon_button(ui, m, icon, label).clicked() {
                    run(app, id);
                }
            }
            divider(ui, m);
            if icon_button(ui, m, "highlight", "Highlight").clicked() {
                set_sub(ctx, Some(Sub::Highlight));
            }
            if icon_button(ui, m, "fontcolor", "Font Color").clicked() {
                set_sub(ctx, Some(Sub::Colour));
            }
        });
    });
}

/// The format pages a sheet can show in place of its tabs (font list, size, highlight, colour).
#[derive(Clone, Copy, PartialEq)]
enum Sub {
    Font,
    Size,
    Highlight,
    Colour,
    Margins,
    Orientation,
    PaperSize,
    Columns,
    Breaks,
    Comments,
    CommentInput,
    LineSpacing,
    Styles,
}

/// What the comment field writes: a new comment on the selection, or a reply in a thread.
#[derive(Clone, Copy, PartialEq)]
enum CommentTarget {
    New,
    Reply(u32),
}

fn target_id() -> egui::Id {
    egui::Id::unique("phone_comment_target")
}

fn comment_target(ctx: &Context) -> CommentTarget {
    ctx.data(|d| d.get_temp(target_id())).unwrap_or(CommentTarget::New)
}

/// Opens the comment field empty, with the keyboard asked for. The caller opens the sheet.
fn comment_field(ctx: &Context, target: CommentTarget) {
    ctx.data_mut(|d| {
        d.insert_temp(target_id(), target);
        d.insert_temp(egui::Id::unique("phone_comment_text"), String::new());
        d.insert_temp(egui::Id::unique("phone_comment_focus"), true);
    });
    set_sub(ctx, Some(Sub::CommentInput));
}

/// Back from a sub-page: a reply returns to the comment list, anything else to the tabs.
fn sub_back(ctx: &Context) {
    let next = match sub(ctx) {
        Some(Sub::CommentInput) if matches!(comment_target(ctx), CommentTarget::Reply(_)) => Some(Sub::Comments),
        _ => None,
    };
    set_sub(ctx, next);
}

/// A tap that lands in a comment's range opens the Comments sheet, as a tap on a commented word does
/// in Word. It fires on the frame after the tap, when the caret has moved. Taps on the sheet, the
/// top bar and the floating bar do not count.
fn tap_into_comment(app: &WordApp, ctx: &Context) -> bool {
    let id = egui::Id::unique("phone_tap_pending");
    let pending = ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    // Read the layout before `ctx.input`: a context lock taken inside another one panics on the web build.
    let (page_top, page_bottom) = (ctx.content_rect().top() + app_bar_h(ctx), bar_top(ctx));
    let released = ctx.input(|i| {
        let on_page = i.pointer.interact_pos().is_some_and(|p| p.y > page_top && p.y < page_bottom);
        i.pointer.primary_released() && !i.pointer.is_decidedly_dragging() && on_page
    });
    let armed = released && menu_tab(ctx).is_none();
    ctx.data_mut(|d| d.insert_temp(id, armed));
    if armed {
        ctx.request_repaint();
    }
    pending && menu_tab(ctx).is_none() && wordcraft_engine::cmd::review::comment_range_at_caret(&app.session).is_some()
}

fn sub_id() -> egui::Id {
    egui::Id::unique("phone_format_sub")
}

fn sub(ctx: &Context) -> Option<Sub> {
    ctx.data(|d| d.get_temp::<Option<Sub>>(sub_id())).flatten()
}

fn set_sub(ctx: &Context, s: Option<Sub>) {
    ctx.data_mut(|d| d.insert_temp(sub_id(), s));
}

/// Standard colours for the font colour grid (our own palette).
pub(crate) const FONT_COLOURS: [&str; 16] = [
    "000000", "FFFFFF", "C00000", "FF0000", "FFC000", "FFFF00", "92D050", "00B050", "00B0F0", "0070C0", "002060", "7030A0", "1F4E79", "2E75B6",
    "A9D18E", "F4B183",
];

fn hex_colour(hex: &str) -> Color32 {
    let v = u32::from_str_radix(hex, 16).unwrap_or(0);
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// One swatch of a colour grid: a filled rounded square, outlined when it is the palette's blank.
fn swatch(ui: &mut Ui, m: Md, fill: Option<Color32>) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(56.0, 44.0), Sense::click());
    paint_state(ui, r, 8, m.on_surface, &resp);
    let body = r.shrink(6.0);
    match fill {
        Some(c) => {
            ui.painter().rect_filled(body, CornerRadius::same(6), c);
        }
        None => {
            ui.painter().rect_stroke(body, CornerRadius::same(6), egui::Stroke::new(1.0, m.outline), egui::StrokeKind::Inside);
            ui.painter().text(body.center(), Align2::CENTER_CENTER, "None", egui::FontId::proportional(11.0), m.on_surface_variant);
        }
    }
    resp
}

/// A format page: back arrow and title, then the list or grid. Each choice applies at the caret
/// or to the selection and keeps the sheet open.
fn format_page(app: &mut WordApp, ui: &mut Ui, m: Md, ctx: &Context, s: Sub) {
    let title = match s {
        Sub::Font => "Font",
        Sub::Size => "Size",
        Sub::Highlight => "Highlight",
        Sub::Colour => "Font Color",
        Sub::Margins => "Margins",
        Sub::Orientation => "Orientation",
        Sub::PaperSize => "Size",
        Sub::Columns => "Columns",
        Sub::Breaks => "Breaks",
        Sub::Comments => "Comments",
        Sub::LineSpacing => "Line Spacing",
        Sub::Styles => "Styles",
        Sub::CommentInput => match comment_target(ctx) {
            CommentTarget::New => "New Comment",
            CommentTarget::Reply(_) => "Reply",
        },
    };
    // The page's header: a back arrow (to the sheet), then the title.
    ui.horizontal(|ui| {
        ui.set_min_height(56.0);
        if icon_button(ui, m, "chevronLeft", "Back").clicked() {
            sub_back(ctx);
        }
        ui.add_space(4.0);
        ui.label(egui::RichText::new(crate::tl!(title).to_string()).font(medium(20.0)).color(m.on_surface));
    });
    ui.add_space(4.0);
    match s {
        Sub::LineSpacing => {
            for id in ["para.single", "para.oneAndHalf", "para.double"] {
                let label = app.session.registry.get(id).map_or(id, |c| c.label);
                if list_row(ui, m, crate::tl!(label), "lineSpacing", false).clicked() {
                    let _ = app.run(id, json!({}));
                    app.canvas.want_focus = false;
                }
            }
            if list_row(ui, m, crate::tl!("Paragraph…"), "lineSpacing", true).clicked() {
                set_sub(ctx, None);
                set_menu(ctx, None);
                let _ = app.run("ui.dialog", json!({"name": "paragraph"}));
            }
        }
        Sub::Styles => {
            // Paragraph styles: Normal and Heading 1 to 3 first, then the others by name.
            let mut names: Vec<String> = app
                .session
                .doc
                .styles
                .styles
                .iter()
                .filter(|st| st.kind == wordcraft_doc::styles::StyleKind::Paragraph)
                .map(|st| st.name.clone())
                .collect();
            let first = ["Normal", "Heading 1", "Heading 2", "Heading 3"];
            names.sort_by_key(|n| (first.iter().position(|f| f == n).unwrap_or(first.len()), n.to_lowercase()));
            names.dedup();
            egui::ScrollArea::vertical().show(ui, |ui| {
                for name in names {
                    if list_row(ui, m, &name, "styles", false).clicked() {
                        let _ = app.run("para.style", json!({"style": name}));
                        app.canvas.want_focus = false;
                    }
                }
            });
        }
        Sub::Font => {
            let fams = app.previews.families();
            egui::ScrollArea::vertical().show(ui, |ui| {
                for f in fams {
                    if list_row(ui, m, &f, "fontdialog", false).clicked() {
                        let name = app.previews.font_stored(&f);
                        let _ = app.run("format.font", json!({"name": name}));
                        app.canvas.want_focus = false;
                    }
                }
            });
        }
        Sub::Size => {
            let st: Value = app.session.run("format.state", &json!({})).unwrap_or_default();
            let cur = st.get("size").and_then(Value::as_f64).unwrap_or(12.0) as f32;
            let sizes = wordcraft_engine::cmd::format::SIZES;
            ui.horizontal(|ui| {
                if text_button(ui, m, "−", m.primary, 56.0).clicked()
                    && let Some(x) = sizes.iter().rev().copied().find(|x| *x < cur)
                {
                    let _ = app.run("format.size", json!({"size": x}));
                }
                ui.label(egui::RichText::new(format!("{cur:.0}")).strong());
                if text_button(ui, m, "+", m.primary, 56.0).clicked()
                    && let Some(x) = sizes.iter().copied().find(|x| *x > cur)
                {
                    let _ = app.run("format.size", json!({"size": x}));
                }
            });
            egui::ScrollArea::vertical().show(ui, |ui| {
                for x in sizes {
                    if list_row(ui, m, &format!("{x}"), "size", false).clicked() {
                        let _ = app.run("format.size", json!({"size": x}));
                    }
                }
            });
        }
        Sub::Highlight => {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for h in wordcraft_doc::props::Highlight::ALL {
                        let fill = h.rgb().map(|c| Color32::from_rgb(c.0, c.1, c.2));
                        if swatch(ui, m, fill).clicked() {
                            let _ = app.run("format.highlight", json!({"color": format!("{h:?}")}));
                            app.canvas.want_focus = false;
                        }
                    }
                });
            });
        }
        // Layout pages: each row runs its command and keeps the sheet open, as the format pages do.
        Sub::Margins | Sub::Orientation | Sub::PaperSize | Sub::Columns | Sub::Breaks => {
            let choices: &[(&str, &str, &str, Value)] = match s {
                Sub::Margins => &[
                    ("Normal", "margins", "layout.margins", json!({"preset": "normal"})),
                    ("Narrow", "margins", "layout.margins", json!({"preset": "narrow"})),
                    ("Moderate", "margins", "layout.margins", json!({"preset": "moderate"})),
                    ("Wide", "margins", "layout.margins", json!({"preset": "wide"})),
                ],
                Sub::Orientation => &[
                    ("Portrait", "printLayout", "layout.orientation", json!({"value": "portrait"})),
                    ("Landscape", "printLayout", "layout.orientation", json!({"value": "landscape"})),
                ],
                Sub::PaperSize => &[
                    ("Letter", "size", "layout.size", json!({"name": "Letter"})),
                    ("Legal", "size", "layout.size", json!({"name": "Legal"})),
                    ("A3", "size", "layout.size", json!({"name": "A3"})),
                    ("A4", "size", "layout.size", json!({"name": "A4"})),
                ],
                Sub::Columns => &[
                    ("One", "printLayout", "layout.columns", json!({"count": 1})),
                    ("Two", "printLayout", "layout.columns", json!({"count": 2})),
                    ("Three", "printLayout", "layout.columns", json!({"count": 3})),
                ],
                _ => &[
                    ("Page", "more", "layout.break", json!({"kind": "page"})),
                    ("Column", "more", "layout.break", json!({"kind": "column"})),
                    ("Text Wrapping", "more", "layout.break", json!({"kind": "textWrapping"})),
                    ("Next Page", "more", "layout.break", json!({"kind": "nextPage"})),
                    ("Continuous", "more", "layout.break", json!({"kind": "continuous"})),
                    ("Even Page", "more", "layout.break", json!({"kind": "evenPage"})),
                    ("Odd Page", "more", "layout.break", json!({"kind": "oddPage"})),
                ],
            };
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (label, icon, id, params) in choices {
                    if list_row(ui, m, label, icon, false).clicked() {
                        let _ = app.run(id, params.clone());
                        app.canvas.want_focus = false;
                    }
                }
            });
        }
        Sub::Comments => comments_page(app, ui, m, ctx),
        Sub::CommentInput => comment_input_page(app, ui, m, ctx),
        Sub::Colour => {
            if list_row(ui, m, crate::tl!("Automatic"), "fontcolor", false).clicked() {
                let _ = app.run("format.color", json!({"color": "auto"}));
                app.canvas.want_focus = false;
            }
            ui.horizontal_wrapped(|ui| {
                for hex in FONT_COLOURS {
                    if swatch(ui, m, Some(hex_colour(hex))).clicked() {
                        let _ = app.run("format.color", json!({"color": hex}));
                        app.canvas.want_focus = false;
                    }
                }
            });
        }
    }
}

/// The top comment of the thread a comment belongs to (its parent chain, bounded by the list).
fn thread_root(list: &[Value], id: u32) -> u32 {
    let mut cur = id;
    for _ in 0..list.len() {
        let parent =
            list.iter().find(|c| c.get("id").and_then(Value::as_u64) == Some(cur as u64)).and_then(|c| c.get("parent")).and_then(Value::as_u64);
        match parent {
            Some(p) => cur = p as u32,
            None => break,
        }
    }
    cur
}

/// The Comments sheet: every comment in reading order with its anchored text, and Reply, Resolve
/// and Delete for each thread. Replies are indented under their comment.
fn comments_page(app: &mut WordApp, ui: &mut Ui, m: Md, ctx: &Context) {
    let list: Vec<Value> = app.session.run("review.comments", &json!({})).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default();
    if list.is_empty() {
        ui.add_space(16.0);
        ui.label(egui::RichText::new(crate::tl!("No comments in this document.").to_string()).color(m.on_surface_variant));
        return;
    }
    egui::ScrollArea::vertical().show(ui, |ui| {
        for c in &list {
            let id = c.get("id").and_then(Value::as_u64).unwrap_or(0) as u32;
            let reply = c.get("parent").is_some_and(|p| !p.is_null());
            let root = thread_root(&list, id);
            let resolved = c.get("resolved").and_then(Value::as_bool).unwrap_or(false);
            let author = c.get("author").and_then(Value::as_str).unwrap_or("");
            let text = c.get("text").and_then(Value::as_str).unwrap_or("").trim_end().to_string();
            let anchor = c.get("anchorText").and_then(Value::as_str).unwrap_or("").to_string();
            let body = |ui: &mut Ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(author).strong());
                    if resolved {
                        ui.label(egui::RichText::new(crate::tl!("Resolved").to_string()).small().color(m.primary));
                    }
                });
                if !reply && !anchor.is_empty() {
                    ui.label(egui::RichText::new(format!("\u{201C}{anchor}\u{201D}")).italics().color(m.on_surface_variant));
                }
                ui.label(egui::RichText::new(text).color(m.on_surface));
                ui.horizontal(|ui| {
                    if text_button(ui, m, crate::tl!("Reply"), m.primary, 64.0).clicked() {
                        comment_field(ctx, CommentTarget::Reply(root));
                    }
                    let toggle = if resolved { crate::tl!("Reopen") } else { crate::tl!("Resolve") };
                    if text_button(ui, m, toggle, m.primary, 80.0).clicked() {
                        let _ = app.run("review.resolveComment", json!({"id": root}));
                    }
                    if text_button(ui, m, crate::tl!("Delete"), m.on_surface_variant, 72.0).clicked() {
                        let _ = app.run("review.deleteComment", json!({"id": id}));
                    }
                });
            };
            if reply {
                ui.indent(("phone_comment_reply", id), body);
            } else {
                body(ui);
            }
            ui.separator();
        }
    });
}

/// The comment field: a multiline box with the keyboard, and Cancel and Add. A new comment goes on
/// the selection and closes the sheet; a reply goes back to the comment list.
fn comment_input_page(app: &mut WordApp, ui: &mut Ui, m: Md, ctx: &Context) {
    let buf_id = egui::Id::unique("phone_comment_text");
    let mut text: String = ctx.data(|d| d.get_temp(buf_id)).unwrap_or_default();
    let focus = ctx.data_mut(|d| d.remove_temp::<bool>(egui::Id::unique("phone_comment_focus"))).unwrap_or(false);
    let field = crate::phone::compact_field(ui, |ui| {
        ui.add(egui::TextEdit::multiline(&mut text).desired_rows(4).desired_width(f32::INFINITY).hint_text(crate::tl!("Write a comment").to_string()))
    });
    if focus {
        field.request_focus();
    }
    ctx.data_mut(|d| d.insert_temp(buf_id, text.clone()));
    ui.add_space(8.0);
    let target = comment_target(ctx);
    let ready = !text.trim().is_empty();
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            let add = ui.add_enabled(ready, egui::Button::new(crate::tl!("Add").to_string()));
            if add.clicked() {
                let done = match target {
                    CommentTarget::New => app.run("review.newComment", json!({"text": text.trim_end()})),
                    CommentTarget::Reply(root) => app.run("review.reply", json!({"id": root, "text": text.trim_end()})),
                };
                if done.is_ok() {
                    ctx.data_mut(|d| d.insert_temp(buf_id, String::new()));
                    finish_comment(ctx, target);
                }
            }
            if text_button(ui, m, crate::tl!("Cancel"), m.primary, 80.0).clicked() {
                finish_comment(ctx, target);
            }
        });
    });
}

/// Leaves the comment field: a reply goes back to the list, a new comment closes the sheet.
fn finish_comment(ctx: &Context, target: CommentTarget) {
    match target {
        CommentTarget::Reply(_) => set_sub(ctx, Some(Sub::Comments)),
        CommentTarget::New => {
            set_sub(ctx, None);
            set_menu(ctx, None);
        }
    }
}

/// The Draw tab's colours and thicknesses. They set the pen in use: a highlighter stays a highlighter,
/// any other tool becomes the pen (the engine's `draw.pen` picks the tool).
fn draw_controls(app: &mut WordApp, ui: &mut Ui, m: Md) {
    let tool = if app.session.view.draw.mode == wordcraft_engine::cmd::draw::DrawMode::Pen(wordcraft_doc::freeform::InkTool::Highlighter) {
        "draw.highlighter"
    } else {
        "draw.pen"
    };
    ui.add_space(8.0);
    tile_section(ui, m, crate::tl!("Colour"));
    ui.horizontal_wrapped(|ui| {
        for hex in ["000000", "C00000", "0070C0", "00B050", "FFC000"] {
            if swatch(ui, m, Some(hex_colour(hex))).clicked() {
                let _ = app.run(tool, json!({"color": hex}));
            }
        }
    });
    ui.add_space(8.0);
    tile_section(ui, m, crate::tl!("Thickness"));
    ui.horizontal(|ui| {
        for (label, width) in [("Thin", 1.5), ("Medium", 3.0), ("Thick", 6.0)] {
            if text_button(ui, m, crate::tl!(label), m.primary, 96.0).clicked() {
                let _ = app.run(tool, json!({"width": width}));
            }
        }
    });
}

/// The Picture tab's controls under its rows: wrapping, alignment and alt text. Each one runs a
/// command, so the sheet adds no picture behaviour of its own.
fn picture_controls(app: &mut WordApp, ui: &mut Ui, m: Md) {
    ui.add_space(8.0);
    tile_section(ui, m, crate::tl!("Wrap Text"));
    ui.horizontal_wrapped(|ui| {
        ui.add_space(16.0);
        for (label, value) in [
            ("Inline", "inline"),
            ("Square", "square"),
            ("Tight", "tight"),
            ("Through", "through"),
            ("Top and Bottom", "topAndBottom"),
            ("Behind Text", "behindText"),
            ("In Front of Text", "inFrontOfText"),
        ] {
            if ui.add(egui::Button::new(crate::tl!(label).to_string())).clicked() {
                let _ = app.run("arrange.wrap", json!({"wrap": value}));
            }
        }
    });
    ui.add_space(8.0);
    tile_section(ui, m, crate::tl!("Align"));
    ui.horizontal(|ui| {
        ui.add_space(16.0);
        for (label, value) in [("Left", "left"), ("Center", "center"), ("Right", "right")] {
            if ui.add(egui::Button::new(crate::tl!(label).to_string())).clicked() {
                let _ = app.run("arrange.align", json!({"value": value}));
            }
        }
    });
    ui.add_space(8.0);
    tile_section(ui, m, crate::tl!("Alt Text"));
    alt_text_field(app, ui);
}

/// The selected picture's description, edited in place. The buffer is kept with the description it
/// started from, so selecting another picture shows that picture's text.
fn alt_text_field(app: &mut WordApp, ui: &mut Ui) {
    let current = match wordcraft_engine::cmd::objects::selected(&app.session) {
        Some((_, wordcraft_doc::para::InlineObject::Image { alt, .. })) => alt,
        _ => String::new(),
    };
    let id = egui::Id::unique("phone_alt_text_buffer");
    let (seen, mut buf): (String, String) = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| (current.clone(), current.clone()));
    if seen != current {
        buf = current.clone();
    }
    ui.horizontal(|ui| {
        ui.add_space(16.0);
        ui.vertical(|ui| {
            crate::phone::compact_field(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut buf)
                        .desired_rows(3)
                        .desired_width(ui.available_width() - 16.0)
                        .hint_text(crate::tl!("Describe this picture").to_string()),
                )
            });
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(crate::tl!("Save").to_string())).clicked() {
                    let _ = app.run("object.altText", json!({"text": buf.clone()}));
                }
                if ui.add(egui::Button::new(crate::tl!("Mark as decorative").to_string())).clicked() {
                    let _ = app.run("object.altText", json!({"decorative": true}));
                }
            });
        });
    });
    ui.data_mut(|d| d.insert_temp(id, (current, buf)));
}

/// A small heading above a row of tiles or swatches.
fn tile_section(ui: &mut Ui, m: Md, label: &str) {
    ui.horizontal(|ui| {
        ui.add_space(16.0);
        ui.label(egui::RichText::new(label).font(medium(14.0)).color(m.on_surface_variant));
    });
}

/// Cell alignment: six tiles in two rows of three, each a small cell with a dot where the text
/// sits. ponytail: the engine takes all nine positions (`table.cellAlign`); the middle row is left
/// out to keep the grid at Word's six tiles.
fn align_tiles(app: &mut WordApp, ui: &mut Ui, m: Md) {
    const TILES: [(&str, &str); 6] = [
        ("Top Left", "topLeft"),
        ("Top Center", "topCenter"),
        ("Top Right", "topRight"),
        ("Bottom Left", "bottomLeft"),
        ("Bottom Center", "bottomCenter"),
        ("Bottom Right", "bottomRight"),
    ];
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(12.0);
        for (label, value) in TILES {
            let (r, resp) = ui.allocate_exact_size(vec2(ICON_BTN, ICON_BTN), Sense::click());
            paint_state(ui, r, 8, m.on_surface, &resp);
            let frame = Rect::from_center_size(r.center(), vec2(28.0, 22.0));
            ui.painter().rect_stroke(frame, CornerRadius::same(2), egui::Stroke::new(1.5, m.on_surface_variant), egui::StrokeKind::Inside);
            let x = if value.ends_with("Left") {
                frame.left() + 6.0
            } else if value.ends_with("Right") {
                frame.right() - 6.0
            } else {
                frame.center().x
            };
            let y = if value.starts_with("top") { frame.top() + 6.0 } else { frame.bottom() - 6.0 };
            ui.painter().circle_filled(Pos2::new(x, y), 3.0, m.primary);
            let clicked = resp.clicked();
            resp.on_hover_text(crate::tl!(label));
            if clicked {
                let _ = app.run("table.cellAlign", json!({"value": value}));
                app.canvas.want_focus = false;
            }
        }
    });
}

/// Shading: colour swatches for the caret's cells, and a swatch that removes the shading.
/// The colours are our own picks, not Word's palette.
fn shading_swatches(app: &mut WordApp, ui: &mut Ui, m: Md) {
    // (tooltip, RRGGBB or None for no shading)
    const SWATCHES: [(&str, Option<&str>); 6] = [
        ("Soft Yellow", Some("FFF2CC")),
        ("Soft Blue", Some("DDEBF7")),
        ("Soft Green", Some("E2EFDA")),
        ("Soft Grey", Some("EDEDED")),
        ("Soft Orange", Some("FCE4D6")),
        ("No Shading", None),
    ];
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(12.0);
        for (label, colour) in SWATCHES {
            let (r, resp) = ui.allocate_exact_size(vec2(ICON_BTN, ICON_BTN), Sense::click());
            paint_state(ui, r, 8, m.on_surface, &resp);
            let c = Rect::from_center_size(r.center(), vec2(30.0, 30.0));
            match colour.and_then(|h| u32::from_str_radix(h, 16).ok()) {
                Some(v) => {
                    ui.painter().rect_filled(c, CornerRadius::same(4), hex(v));
                    ui.painter().rect_stroke(c, CornerRadius::same(4), egui::Stroke::new(1.0, m.outline_variant), egui::StrokeKind::Inside);
                }
                None => {
                    ui.painter().rect_stroke(c, CornerRadius::same(4), egui::Stroke::new(1.5, m.on_surface_variant), egui::StrokeKind::Inside);
                    ui.painter().line_segment([c.left_bottom(), c.right_top()], egui::Stroke::new(1.5, m.on_surface_variant));
                }
            }
            let clicked = resp.clicked();
            resp.on_hover_text(crate::tl!(label));
            if clicked {
                let value = colour.map_or(Value::Null, |h| json!(h));
                let _ = app.run("table.shading", json!({"color": value}));
                app.canvas.want_focus = false;
            }
        }
    });
}

/// The tab picker: a rounded field showing the current tab, and a menu of the tabs under it.
/// Picking one closes the menu and shows that tab's rows.
fn tab_dropdown(ui: &mut Ui, m: Md, ctx: &Context, tab: usize, shown: [bool; 8]) {
    let label = crate::tl!(TABS[tab]).to_string();
    let font = medium(16.0);
    let text_w = ui.ctx().fonts_mut(|f| f.layout_no_wrap(label.clone(), font.clone(), m.on_surface).size().x);
    let (r, resp) = ui.allocate_exact_size(vec2(text_w + 56.0, 40.0), Sense::click());
    ui.painter().rect_filled(r, CornerRadius::same(20), m.surface_high);
    paint_state(ui, r, 20, m.on_surface, &resp);
    ui.painter().text(Pos2::new(r.left() + 16.0, r.center().y), Align2::LEFT_CENTER, label, font, m.on_surface);
    // The field's arrow: a small triangle pointing down.
    let c = Pos2::new(r.right() - 20.0, r.center().y);
    let arrow = vec![c + vec2(-6.0, -3.0), c + vec2(6.0, -3.0), c + vec2(0.0, 3.0)];
    ui.painter().add(egui::Shape::convex_polygon(arrow, m.on_surface_variant, egui::Stroke::NONE));
    egui::Popup::menu(&resp).show(|ui| {
        ui.set_min_width(200.0);
        for (i, name) in TABS.iter().enumerate() {
            if !shown[i] {
                continue;
            }
            let selected = i == tab;
            let (row, row_resp) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::click());
            let ink = if selected { m.on_primary_container } else { m.on_surface };
            if selected {
                ui.painter().rect_filled(row, CornerRadius::same(24), m.primary_container);
            } else {
                paint_state(ui, row, 24, m.on_surface, &row_resp);
            }
            let font = if selected { medium(16.0) } else { regular(16.0) };
            ui.painter().text(Pos2::new(row.left() + 16.0, row.center().y), Align2::LEFT_CENTER, crate::tl!(name), font, ink);
            if row_resp.clicked() {
                set_menu(ctx, Some(i));
                ui.close();
            }
        }
    });
}

/// The icon of a menu row, by its command.
pub(crate) fn row_icon(id: &str) -> &'static str {
    match id {
        "edit.paste" => "paste",
        "format.highlight" => "highlight",
        "ui.colors" => "fontcolor",
        "ui.font" => "fontdialog",
        "ui.paragraph" => "lineSpacing",
        "format.clear" => "clear",
        "file.save" => "save",
        "edit.repeat" => "redo",
        "insert.blankPage" => "blankPage",
        "insert.table" => "table",
        "insert.picture" => "picture",
        "insert.shape" => "shapes",
        "insert.textBox" => "textBox",
        "insert.header" => "header",
        "insert.pageNumber" => "pageNumber",
        "insert.equation" => "equation",
        "references.footnote" => "footnote",
        "references.endnote" => "endnote",
        "table.insertRowAbove" => "insertAbove",
        "table.insertRowBelow" => "insertBelow",
        "table.insertColumnLeft" => "insertLeft",
        "table.insertColumnRight" => "insertRight",
        "table.deleteRow" => "deleteRow",
        "table.deleteColumn" => "deleteColumn",
        "table.deleteTable" => "deleteTable",
        "table.merge" => "merge",
        "table.split" => "splitCells",
        "table.autofitContents" | "table.autofitWindow" => "autofit",
        "table.distributeRows" => "distributeRows",
        "table.distributeColumns" => "distributeCols",
        "table.allBorders" | "table.noBorders" | "table.outsideBorders" | "table.insideBorders" => "borders",
        "table.styleGrid" | "table.stylePlain" => "styles",
        "table.properties" => "properties",
        id if id.starts_with("table.") => "table",
        "picture.size" => "size",
        "ui.crop" => "crop",
        "arrange.rotate.right" => "rotateRight",
        "arrange.rotate.left" => "rotateLeft",
        "arrange.flipH" => "flipH",
        "arrange.flipV" => "flipV",
        "text.delete" => "trash",
        id if id.starts_with("picture.effects.") => "effects",
        "picture.style.simpleFrame" => "picFrame",
        "picture.style.shadow" => "picShadow",
        "picture.style.rounded" => "picRounded",
        "picture.corrections.brighter" => "brighter",
        "picture.corrections.darker" => "darker",
        "picture.corrections.contrast" => "contrast",
        "picture.reset" => "resetPicture",
        id if id.starts_with("picture.") || id.starts_with("arrange.") => "picture",
        "layout.margins" => "margins",
        "layout.orientation" => "orientation",
        "layout.size" => "size",
        "layout.columns" => "columns",
        "layout.break" => "breaks",
        "review.spelling" => "spelling",
        "review.wordCount" => "wordCount",
        "review.trackChanges" => "trackChanges",
        "review.nextChange" => "nextChange",
        "review.previousChange" => "prevChange",
        "review.acceptAll" | "review.accept" => "accept",
        "review.rejectAll" | "review.reject" => "reject",
        "review.newComment" => "newComment",
        "review.comments" => "showComments",
        "review.nextComment" => "nextComment",
        "review.previousComment" => "prevComment",
        "review.readAloud" => "readAloud",
        "draw.pen" => "pen",
        "draw.highlighter" => "highlight",
        "draw.eraser" => "eraser",
        "draw.lasso" => "lasso",
        "draw.select" => "select",
        "view.webLayout" => "webLayout",
        "phone.printView" => "printLayout",
        "view.zoomIn" => "zoomIn",
        "view.zoomOut" => "zoomOut",
        "view.onePage" => "onePage",
        "view.multiplePages" => "multiplePages",
        "view.pageWidth" => "pageWidth",
        "view.draft" => "draft",
        "view.marks" => "pilcrow",
        "view.darkMode" => "darkMode",
        "view.readMode" => "readMode",
        _ => "more",
    }
}

/// Whether a menu row opens a sub-menu or a dialog: those rows show a chevron, as Word's do.
fn row_chevron(id: &str) -> bool {
    matches!(
        id,
        "format.highlight"
            | "ui.colors"
            | "layout.margins"
            | "layout.orientation"
            | "layout.size"
            | "layout.columns"
            | "layout.break"
            | "review.comments"
    )
}

/// A Material list item: 48 pt (the Android minimum touch target; was 56 pt), an icon, the label
/// at 16 pt, a chevron for rows that open more, and a state layer on hover and press.
pub(crate) fn list_row(ui: &mut Ui, m: Md, label: &str, icon: &str, chevron: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), LIST_ROW_H), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, crate::tl!(label)));
    paint_state(ui, r, 0, m.on_surface, &resp);
    let mid = r.center().y;
    icons::paint(ui.painter(), Rect::from_center_size(Pos2::new(r.left() + 36.0, mid), vec2(24.0, 24.0)), icon, m.on_surface_variant, m.primary);
    ui.painter().text(Pos2::new(r.left() + 72.0, mid), Align2::LEFT_CENTER, crate::tl!(label), regular(16.0), m.on_surface);
    if chevron {
        let c = Pos2::new(r.right() - 28.0, mid);
        let stroke = egui::Stroke::new(2.0, m.on_surface_variant);
        ui.painter().line_segment([c + vec2(-3.0, -6.0), c + vec2(3.0, 0.0)], stroke);
        ui.painter().line_segment([c + vec2(3.0, 0.0), c + vec2(-3.0, 6.0)], stroke);
    }
    resp
}

/// A full-width 48 pt row with only a label, no icon or chevron: a choice in a list, such as the
/// File pages' export formats. A state layer shows on hover and press.
pub(crate) fn text_row(ui: &mut Ui, m: Md, label: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), LIST_ROW_H), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, crate::tl!(label)));
    paint_state(ui, r, 0, m.on_surface, &resp);
    ui.painter().text(Pos2::new(r.left() + 16.0, r.center().y), Align2::LEFT_CENTER, crate::tl!(label), regular(16.0), m.on_surface);
    resp
}

/// A switch's track: 52 x 32 pt, as Android's settings draw it.
const SWITCH_W: f32 = 52.0;
const SWITCH_H: f32 = 32.0;

/// An on/off setting on the phone (Update 36): a full-width row with the label on the left and a
/// switch on the right, like Android's settings. The whole row toggles and is 48 pt or taller. It
/// is a checkbox to a screen reader, named by `text`, which the caller has already translated. Help
/// text goes under the row.
pub(crate) fn toggle_row(ui: &mut Ui, value: &mut bool, text: &str) -> egui::Response {
    let m = md(ui.ctx());
    let enabled = ui.is_enabled();
    let color = if enabled { m.on_surface } else { state(m.on_surface, 97) };
    // The label wraps before the switch, so a long label never runs under it.
    let text_w = (ui.available_width() - 16.0 - 16.0 - SWITCH_W - 16.0).max(40.0);
    let galley = ui.painter().layout(text.to_string(), regular(16.0), color, text_w);
    let height = (galley.size().y + 24.0).max(TOUCH_H);
    let (r, mut resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    if enabled && resp.clicked() {
        *value = !*value;
        resp.mark_changed();
    }
    let on = *value;
    resp.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::CheckBox, enabled, on, text));
    paint_state(ui, r, 0, m.on_surface, &resp);
    let painter = ui.painter();
    painter.galley(Pos2::new(r.left() + 16.0, r.center().y - galley.size().y / 2.0), galley, color);
    // The thumb slides across and grows as the switch turns on (Material's sizes: 16 pt off, 24 pt on).
    let t = ui.ctx().animate_bool_responsive(resp.id, on);
    let track = Rect::from_center_size(Pos2::new(r.right() - 16.0 - SWITCH_W / 2.0, r.center().y), vec2(SWITCH_W, SWITCH_H));
    let (fill, edge, thumb) = if on { (m.primary, m.primary, m.on_primary) } else { (m.surface_high, m.outline, m.outline) };
    let fade = |c: Color32| if enabled { c } else { state(c, 97) };
    let edge_stroke = if on { egui::Stroke::NONE } else { egui::Stroke::new(2.0, fade(edge)) };
    painter.rect(track, CornerRadius::same((SWITCH_H / 2.0) as u8), fade(fill), edge_stroke, egui::StrokeKind::Inside);
    let radius = 8.0 + 4.0 * t;
    let x = track.left() + 16.0 + (SWITCH_W - 32.0) * t;
    painter.circle_filled(Pos2::new(x, track.center().y), radius, fade(thumb));
    resp
}

// Dialogs as bottom sheets (Update 22). Every dialog that opens on the phone goes through
// `dialog_sheet`, and its OK/Cancel row through `dialogs::buttons`, which lands in the sheet's footer.

/// The touch target of a dialog control (buttons, checkboxes, radio buttons, combo boxes, text
/// fields): Android's 48 pt minimum.
pub const TOUCH_H: f32 = 48.0;
/// A sheet's title row: the dialog name and its close button.
const SHEET_TITLE_H: f32 = 56.0;
/// The pinned action row: one 48 pt row of buttons with 12 pt above and below.
const SHEET_FOOTER_H: f32 = TOUCH_H + 24.0;
/// The gutter at a sheet's sides and under its content.
const SHEET_GUTTER: f32 = 16.0;
/// A sheet's top corner radius (Material's large shape).
const SHEET_R: u8 = 28;
/// A sheet taller than this share of the screen takes the whole screen.
const SHEET_FULL: f32 = 0.85;

fn sheet_height_key() -> egui::Id {
    egui::Id::unique("phone_dialog_sheet_h")
}

fn sheet_footer_key() -> egui::Id {
    egui::Id::unique("phone_dialog_footer")
}

fn sheet_wanted_key() -> egui::Id {
    egui::Id::unique("phone_dialog_footer_wanted")
}

/// The sheet's pinned action row this frame, or None when no sheet has one open. Asking for it also
/// marks that the open sheet has an action row, so the next frame reserves the space for it.
pub(crate) fn footer(ctx: &Context) -> Option<Rect> {
    ctx.data_mut(|d| d.insert_temp(sheet_wanted_key(), true));
    ctx.data(|d| d.get_temp::<Rect>(sheet_footer_key()))
}

/// Touch sizing for a dialog's controls, set once on the sheet's Ui and inherited by its children:
/// a 48 pt minimum height for buttons, checkboxes, radio buttons, combo boxes and sliders
/// (`interact_size`), taller padding for text fields, and 16 pt text.
pub(crate) fn touch_style(ui: &mut Ui) {
    let style = ui.style_mut();
    style.spacing.interact_size.y = TOUCH_H;
    style.spacing.button_padding = vec2(12.0, 12.0);
    for ts in [egui::TextStyle::Body, egui::TextStyle::Button] {
        style.text_styles.insert(ts, regular(16.0));
    }
}

/// A single-line text field: 48 pt tall on the phone, where Android asks for that touch target
/// (egui's TextEdit ignores `interact_size`, so the height is its `min_size`). Unchanged on desktop.
pub(crate) fn touch_edit<'t>(ui: &Ui, edit: egui::TextEdit<'t>) -> egui::TextEdit<'t> {
    if active(ui.ctx()) { edit.min_size(vec2(0.0, TOUCH_H)).align(egui::Align2::LEFT_CENTER) } else { edit }
}

/// Runs `add` (a plain text field) on the phone with the pre-0.37 text field sizing: no height floor
/// from `interact_size` (48 pt here, see `touch_style`), and the button padding that `touch_style`
/// sets for buttons (12 pt) is not the field's frame margin, which is 4 x 2 pt as before. The
/// field keeps its own height and its text stays centred. The change stays inside this scope.
/// Unchanged on desktop.
pub(crate) fn compact_field<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    if active(ui.ctx()) {
        ui.scope(|ui| {
            let spacing = &mut ui.style_mut().spacing;
            spacing.interact_size.y = 0.0;
            spacing.button_padding = vec2(4.0, 2.0);
            add(ui)
        })
        .inner
    } else {
        add(ui)
    }
}

/// Shows a dialog as a bottom sheet on the phone: the full width of the screen, a title row with a
/// close button, the body scrolling in the space left, and its action row pinned at the bottom
/// (see `footer`). The sheet is as tall as its content was last frame, and the whole screen once
/// that is over 85% of it. Escape closes it, as Back does, unless a popup is open over it. `body`
/// returns true to close. Returns whether to close, and the sheet's response.
pub(crate) fn dialog_sheet(ctx: &Context, id: egui::Id, title: &str, body: impl FnOnce(&mut Ui) -> bool) -> (bool, egui::Response) {
    let m = md(ctx);
    let screen = ctx.content_rect();
    let max_h = screen.height() * SHEET_FULL;
    let wanted = ctx.data_mut(|d| {
        let w = d.get_temp::<bool>(sheet_wanted_key()).unwrap_or(true);
        d.insert_temp(sheet_wanted_key(), false);
        w
    });
    let total = ctx.data(|d| d.get_temp::<f32>(sheet_height_key())).unwrap_or(max_h);
    let full = total >= max_h;
    let h = if full { screen.height() } else { total };
    let rect = Rect::from_min_max(Pos2::new(screen.left(), screen.bottom() - h), screen.right_bottom());
    let footer_h = if wanted { SHEET_FOOTER_H } else { 0.0 };
    let footer_rect = wanted.then(|| Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - SHEET_FOOTER_H), rect.right_bottom()));
    let body_rect = Rect::from_min_max(Pos2::new(rect.left(), rect.top() + SHEET_TITLE_H), Pos2::new(rect.right(), rect.bottom() - footer_h));
    ctx.data_mut(|d| match footer_rect {
        Some(r) => {
            d.insert_temp(sheet_footer_key(), r);
        }
        None => d.remove::<Rect>(sheet_footer_key()),
    });
    let mut close = false;
    let out = egui::Area::new(id).order(Order::Foreground).fixed_pos(rect.min).constrain(false).movable(false).show(ctx, |ui| {
        // Claim the sheet's rect: the area sizes to what it allocates, and a tap on the sheet must not
        // reach the page under it.
        ui.allocate_rect(rect, Sense::hover());
        let radius = if full { CornerRadius::ZERO } else { CornerRadius { nw: SHEET_R, ne: SHEET_R, sw: 0, se: 0 } };
        ui.painter().rect_filled(rect, radius, m.surface_low);
        let title_rect = Rect::from_min_size(rect.min, vec2(rect.width(), SHEET_TITLE_H));
        ui.painter().text(
            Pos2::new(title_rect.left() + SHEET_GUTTER, title_rect.center().y),
            Align2::LEFT_CENTER,
            crate::tl!(title),
            medium(18.0),
            m.on_surface,
        );
        let mut title_ui = ui.new_child(egui::UiBuilder::new().max_rect(title_rect).layout(Layout::right_to_left(egui::Align::Center)));
        close = icon_button(&mut title_ui, m, "close", "Close").clicked();
        let mut body_ui =
            ui.new_child(egui::UiBuilder::new().max_rect(body_rect.shrink2(vec2(SHEET_GUTTER, 0.0))).layout(Layout::top_down(egui::Align::Min)));
        let scroll = egui::ScrollArea::vertical().id_salt(id.with("body")).auto_shrink([false, false]).max_height(body_rect.height()).show(
            &mut body_ui,
            |ui| {
                touch_style(ui);
                body(ui)
            },
        );
        close |= scroll.inner;
        let total_now = SHEET_TITLE_H + scroll.content_size.y + SHEET_GUTTER + footer_h;
        ctx.data_mut(|d| d.insert_temp(sheet_height_key(), total_now));
        if let Some(f) = footer_rect {
            ui.painter().line_segment([f.left_top(), f.right_top()], egui::Stroke::new(1.0, m.outline_variant));
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) && !egui::Popup::is_any_open(ui.ctx()) && !crate::colors::is_open(ui.ctx()) {
            close = true;
        }
    });
    (close, out.response)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Upstream's Auto interface-size cap (#4030) keeps a 900 x 460 pt desktop window on screen; on
    /// a phone it would shrink the 2.625x density of a 1080 x 2400 px screen to 1.2x and lose the
    /// phone layout. A phone screen keeps its density; a larger screen under 900 pt wide (a tablet
    /// held upright) is still capped.
    #[test]
    fn auto_size_keeps_a_phone_screens_density() {
        for (px, native, capped) in [((1080.0, 2400.0), 2.625_f32, false), ((1600.0, 2560.0), 2.5, true)] {
            let mut app = crate::WordApp::new(wordcraft_engine::Session::new(wordcraft_doc::Document::new()), crate::Services::default());
            let ctx = Context::default();
            for _ in 0..3 {
                let mut input = egui::RawInput::default();
                let points = egui::vec2(px.0, px.1) / (native * ctx.zoom_factor());
                input.viewports.insert(
                    egui::ViewportId::ROOT,
                    egui::ViewportInfo { native_pixels_per_point: Some(native), monitor_size: Some(points), ..Default::default() },
                );
                ctx.run_ui(input, |ui| app.logic(ui.ctx())).drop_without_applying_deltas();
            }
            let drawn = ctx.zoom_factor() * native;
            if capped {
                assert!(drawn < native, "a {px:?} px desktop screen at {native}x is capped: {drawn}");
            } else {
                assert!((drawn - native).abs() < 1e-3, "a {px:?} px phone keeps {native}x: {drawn}");
            }
        }
    }

    #[test]
    fn phone_layout_starts_below_the_breakpoint() {
        assert!(is_narrow(390.0));
        assert!(is_narrow(MAX_WIDTH - 1.0));
        assert!(!is_narrow(MAX_WIDTH));
        assert!(!is_narrow(1440.0));
        // A phone in landscape is decided by its shorter side (the 390 pt height), not its width.
        assert!(is_narrow(390.0));
    }

    #[test]
    fn table_tab_rows_are_table_commands() {
        assert_eq!(TABS[TABLE_TAB], "Table");
        for (label, id) in rows(TABLE_TAB) {
            assert!(id.starts_with("table."), "{label} runs {id}");
        }
    }

    #[test]
    fn picture_tab_rows_are_picture_commands() {
        assert_eq!(TABS[PICTURE_TAB], "Picture");
        for (label, id) in rows(PICTURE_TAB) {
            let ok = id.starts_with("picture.") || id.starts_with("arrange.") || matches!(*id, "ui.crop" | "text.delete");
            assert!(ok, "{label} runs {id}");
        }
    }

    /// Style, correction and reset rows get their own icons, not the generic picture.
    #[test]
    fn phone_picture_rows_have_their_own_icons() {
        for (label, id) in rows(PICTURE_TAB) {
            if id.starts_with("picture.style.") || id.starts_with("picture.corrections.") || *id == "picture.reset" {
                assert_ne!(row_icon(id), "picture", "{label} runs {id}");
            }
        }
    }

    /// Update 26: Home's sheet has Font… and Paragraph… rows, and each opens its full dialog.
    #[test]
    fn home_rows_open_the_font_and_paragraph_dialogs() {
        for (label, id, dialog) in [("Font…", "ui.font", "font"), ("Paragraph…", "ui.paragraph", "paragraph")] {
            assert!(rows(0).contains(&(label, id)), "Home has the {label} row");
            let mut app = crate::WordApp::new(wordcraft_engine::Session::new(wordcraft_doc::Document::new()), crate::Services::default());
            run(&mut app, id);
            assert_eq!(app.dialog.as_ref().map(|d| d.name()), Some(dialog), "{label} opens the {dialog} dialog");
        }
    }

    /// Item 4: the icon bars are off by default, and each icon names the same command as the text
    /// row it stands for, so an icon does what its row does.
    #[test]
    fn compact_bar_icons_are_the_rows_they_stand_for() {
        let layout = TABS.iter().position(|t| *t == "Layout").unwrap_or(0);
        assert!(compact_bar(false, TABLE_TAB).is_empty(), "the icon bar is off by default");
        assert!(compact_bar(false, layout).is_empty());
        for tab in [TABLE_TAB, layout] {
            let shown = compact_bar(true, tab);
            assert!(!shown.is_empty(), "tab {} has an icon bar", TABS[tab]);
            for (_, label, id) in shown {
                assert!(rows(tab).iter().any(|(l, i)| i == id && l == label), "{id} ({label}) is a text row of the tab");
            }
        }
        assert_eq!(compact_bar(true, TABLE_TAB).len(), 8, "insert, delete, merge and split");
    }

    /// Update 32: the icon bars span the sheet's full width. Four buttons to a row, evenly spaced,
    /// with the first and last of each row near the sheet's two edges.
    #[test]
    fn icon_bars_fill_the_sheet_width() {
        use egui_kittest::kittest::Queryable;
        let layout = TABS.iter().position(|t| *t == "Layout").unwrap_or(0);
        for tab in [TABLE_TAB, layout] {
            let mut app = crate::WordApp::new(wordcraft_engine::Session::new(wordcraft_doc::Document::new()), crate::Services::default());
            // The icon bars belong to the List style's sheets.
            app.ui.phone_list_style = true;
            let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(412.0, 915.0)).build_ui_state(
                |ui, app: &mut crate::WordApp| {
                    let ctx = ui.ctx().clone();
                    app.logic(&ctx);
                    app.ui(ui);
                },
                app,
            );
            h.run_steps(3);
            // The Table tab shows only with the caret in a table.
            h.state_mut().run("insert.table", json!({"rows": 2, "cols": 2})).unwrap();
            h.run_steps(3);
            let ctx = h.ctx.clone();
            open_menu(h.state_mut(), &ctx, tab);
            h.run_steps(4);
            let names: Vec<&str> = compact_bar(true, tab).iter().map(|b| b.1).collect();
            let center = |h: &egui_kittest::Harness<'_, crate::WordApp>, name: &str| {
                h.get_by_role_and_label(egui::accesskit::Role::Button, name).rect().center()
            };
            let sheet = h.ctx.data(|d| d.get_temp::<egui::Rect>(sheet_rect_id())).expect("the tab sheet is laid out");
            let (first, second) = (center(&h, names[0]), center(&h, names[1]));
            let (third, last) = (center(&h, names[2]), center(&h, names[BAR_COLUMNS - 1]));
            assert!(first.x - sheet.left() < 70.0, "{}: the first icon is at the left edge: {first:?} {sheet:?}", TABS[tab]);
            assert!(sheet.right() - last.x < 70.0, "{}: the last icon is at the right edge: {last:?} {sheet:?}", TABS[tab]);
            let step = second.x - first.x;
            assert!(step > 60.0, "{}: the icons are spread out: step {step}", TABS[tab]);
            assert!((third.x - second.x - step).abs() < 1.0 && (last.x - third.x - step).abs() < 1.0, "{}: even columns", TABS[tab]);
        }
    }

    #[test]
    fn every_tab_has_rows() {
        for (tab, name) in TABS.iter().enumerate() {
            assert!(!rows(tab).is_empty(), "tab {} has no rows", name);
        }
    }
}
