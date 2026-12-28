//! Sankasi OS: the whole menu in the desktop's top bar. The macOS build has its own menu tree (native_menu.rs, muda);
//! this is the same tree for Sankasi, lowered to the desktop's app-menu file through craft-menu's Sankasi backend, and
//! what a row chooses runs the way the macOS menu runs it. `None` off Sankasi: nothing is installed and the ribbon
//! stays the only menu.

use std::cell::RefCell;
use std::time::{Duration, Instant};

use craft_menu::{CommandRef, Gate, ItemRole, MenuRole, LayoutOptions, MenuBar, NativeMenu, Row, Target, from_items, layout, sankasi};
use craft_ui::contract::Tracked;
use gridcraft_ui_egui::SheetApp;
use serde_json::{Value, json};

type Entry = (&'static str, &'static str, Option<&'static str>);

const QUIT: &str = "app.quit";
const NAME: &str = "Spreadsheet";

/// (menu, rows): (label, command or `dialog:name[:arg]`, shortcut). `-` is a separator.
fn tree() -> Vec<(&'static str, Vec<Entry>)> {
    vec![
        (
            "File",
            vec![
                ("New Workbook", "file.new", Some("Cmd+N")),
                ("New from Sample…", "dialog:start", None),
                ("Open…", "file.open", Some("Cmd+O")),
                ("-", "", None),
                ("Close", "file.close", Some("Cmd+W")),
                ("Save", "file.save", Some("Cmd+S")),
                ("Save As…", "file.saveAs", Some("Cmd+Shift+S")),
                ("Export as PDF…", "file.exportPdf", None),
                ("Export as CSV…", "dialog:saveCopy:csv", None),
                ("Save as Web Page…", "dialog:saveCopy:html", None),
                ("-", "", None),
                ("Page Setup…", "dialog:pageSetup", None),
                ("Print…", "file.print", Some("Cmd+P")),
                ("-", "", None),
                ("Properties…", "dialog:backstage:info", None),
            ],
        ),
        (
            "Edit",
            vec![
                ("Undo", "edit.undo", Some("Cmd+Z")),
                ("Redo", "edit.redo", Some("Cmd+Shift+Z")),
                ("-", "", None),
                ("Cut", "edit.cut", Some("Cmd+X")),
                ("Copy", "edit.copy", Some("Cmd+C")),
                ("Paste", "edit.paste", Some("Cmd+V")),
                ("Paste Special…", "dialog:pasteSpecial", Some("Ctrl+Cmd+V")),
                ("-", "", None),
                ("Fill Down", "edit.fillDown", None),
                ("Fill Right", "edit.fillRight", None),
                ("Series…", "dialog:series", None),
                ("Flash Fill", "edit.flashFill", None),
                ("-", "", None),
                ("Clear All", "edit.clearAll", None),
                ("Clear Formats", "edit.clearFormats", None),
                ("Clear Contents", "edit.clearContents", None),
                ("-", "", None),
                ("Delete…", "dialog:deleteCells", None),
                ("Delete Sheet", "home.deleteSheet", None),
                ("-", "", None),
                ("Find…", "dialog:find", Some("Cmd+F")),
                ("Replace…", "dialog:find:replace", Some("Cmd+H")),
                ("Name…", "dialog:defineName", None),
            ],
        ),
        (
            "View",
            vec![
                ("Normal", "view.normal", None),
                ("Page Layout", "view.pageLayout", None),
                ("Page Break Preview", "view.pageBreakPreview", None),
                ("-", "", None),
                ("Formula Bar", "view.formulaBar", None),
                ("Gridlines", "view.gridlines", None),
                ("Headings", "view.headings", None),
                ("-", "", None),
                ("Zoom 100%", "view.zoom100", None),
                ("Zoom to Selection", "view.zoomToSelection", None),
                ("-", "", None),
                ("Freeze Panes", "view.freezePanes", None),
                ("Freeze Top Row", "view.freezeTopRow", None),
                ("Freeze First Column", "view.freezeFirstColumn", None),
                ("Unfreeze Panes", "view.unfreezePanes", None),
                ("Split", "view.split", None),
            ],
        ),
        (
            "Insert",
            vec![
                ("Table", "insert.table", None),
                ("Chart", "insert.chart", None),
                ("Recommended Charts", "insert.recommendedCharts", None),
                ("PivotTable", "insert.pivotTable", None),
                ("-", "", None),
                ("Picture…", "dialog:insertPicture", None),
                ("Text Box", "insert.textBox", None),
                ("Link…", "dialog:insertLink", None),
                ("Checkbox", "insert.checkbox", None),
                ("-", "", None),
                ("New Comment", "dialog:comment", None),
                ("New Note", "dialog:note", None),
            ],
        ),
        (
            "Format",
            vec![
                ("Cells…", "dialog:formatCells", Some("Cmd+1")),
                ("Row Height…", "dialog:rowHeight", None),
                ("AutoFit Row Height", "home.autofitRowHeight", None),
                ("Column Width…", "dialog:columnWidth", None),
                ("AutoFit Column Width", "home.autofitColumnWidth", None),
                ("-", "", None),
                ("Hide Rows", "home.hideRows", None),
                ("Unhide Rows", "home.unhideRows", None),
                ("Hide Columns", "home.hideColumns", None),
                ("Unhide Columns", "home.unhideColumns", None),
                ("-", "", None),
                ("Rename Sheet…", "dialog:renameSheet", None),
                ("Hide Sheet", "sheet.hide", None),
                ("Unhide Sheet…", "sheet.unhide", None),
                ("-", "", None),
                ("Conditional Formatting…", "dialog:manageRules", None),
                ("Format as Table", "home.formatAsTable", None),
            ],
        ),
        (
            "Tools",
            vec![
                ("Spelling…", "dialog:spelling", None),
                ("Workbook Statistics", "dialog:statistics", None),
                ("Check Accessibility", "dialog:accessibility", None),
                ("-", "", None),
                ("Protect Sheet…", "dialog:protectSheet", None),
                ("Protect Workbook", "review.protectWorkbook", None),
                ("-", "", None),
                ("Goal Seek…", "dialog:goalSeek", None),
                ("Error Checking…", "dialog:errorChecking", None),
                ("Evaluate Formula…", "dialog:evaluateFormula", None),
                ("-", "", None),
                ("Record Actions", "automate.recordActions", None),
                ("Command Palette…", "dialog:commandSearch", Some("Cmd+Shift+P")),
            ],
        ),
        (
            "Data",
            vec![
                ("Sort…", "dialog:sort", None),
                ("Sort A to Z", "data.sortAscending", None),
                ("Sort Z to A", "data.sortDescending", None),
                ("Filter", "data.filter", None),
                ("Clear Filter", "data.clearFilter", None),
                ("-", "", None),
                ("Text to Columns…", "dialog:textToColumns", None),
                ("Remove Duplicates…", "dialog:removeDuplicates", None),
                ("Data Validation…", "dialog:dataValidation", None),
                ("-", "", None),
                ("Group", "data.group", None),
                ("Ungroup", "data.ungroup", None),
                ("Show Detail", "data.showDetail", None),
                ("Hide Detail", "data.hideDetail", None),
                ("Subtotal…", "dialog:subtotal", None),
                ("-", "", None),
                ("Calculate Now", "formulas.calculateNow", None),
            ],
        ),
        (
            "Window",
            vec![("New Window", "view.newWindow", None), ("Arrange All", "view.arrangeAll", None), ("Next Sheet", "sheet.next", None), ("Previous Sheet", "sheet.previous", None)],
        ),
        ("Help", vec![("Contributors…", "dialog:about:Contributors", None), ("About Spreadsheet", "dialog:about", None)]),
    ]
}

const TOPS: &[&str] = &["File", "Edit", "View", "Insert", "Format", "Tools", "Data", "Window", "Help"];

struct Installed {
    native: NativeMenu,
    model: Tracked<MenuBar>,
    at: Instant,
    disabled: Vec<&'static str>,
}

thread_local! {
    static STATE: RefCell<(bool, Option<Installed>)> = const { RefCell::new((false, None)) };
}

/// Whether a menu id is an engine command (not a dialog) and so has an enabled state in the command list.
fn command_ids() -> Vec<&'static str> {
    tree().into_iter().flat_map(|(_, rows)| rows).filter(|r| r.0 != "-" && !r.1.starts_with("dialog:")).map(|r| r.1).collect()
}

/// The menus as craft-menu's model; `disabled` lists the engine commands that cannot run now.
fn build(disabled: &[&str]) -> MenuBar {
    let mut rows: Vec<Row> = Vec::new();
    for (top, entries) in tree() {
        let mut pending_separator = false;
        for (label, id, key) in entries {
            if label == "-" {
                pending_separator = true;
                continue;
            }
            let _ = pending_separator;
            pending_separator = false;
            let mut row = Row::new(&[top], CommandRef::new(id), label).enabled(!disabled.contains(&id));
            if let Some(Ok(chord)) = key.map(|k| k.parse::<craft_menu::Chord>()) {
                row.shortcut = Some(chord);
            }
            rows.push(row);
        }
    }
    rows.push(Row::new(&["File"], CommandRef::new(QUIT), format!("Quit {NAME}")));
    let mut bar = from_items(TOPS, &rows);
    for menu in &mut bar.menus {
        menu.role = match menu.title.as_str() {
            "File" => MenuRole::File,
            "Edit" => MenuRole::Edit,
            "View" => MenuRole::View,
            "Window" => MenuRole::Window,
            "Help" => MenuRole::Help,
            _ => MenuRole::Other,
        };
    }
    bar.tag_item(&CommandRef::new(QUIT), ItemRole::Quit);
    bar
}

/// Runs a chosen id the way the macOS menu does (native_menu.rs, `poll`).
fn run(app: &mut SheetApp, ctx: &egui::Context, viewport: egui::ViewportId, id: &str) {
    if id == QUIT {
        app.request_quit(ctx);
        return;
    }
    if app.text_box_editor.is_some() {
        let clipboard = match id {
            "edit.copy" => Some(egui::ViewportCommand::RequestCopy),
            "edit.cut" => Some(egui::ViewportCommand::RequestCut),
            "edit.paste" => Some(egui::ViewportCommand::RequestPaste),
            _ => None,
        };
        if let Some(command) = clipboard {
            ctx.send_viewport_cmd_to(viewport, command);
            return;
        }
    }
    if let Some(rest) = id.strip_prefix("dialog:") {
        let (name, arg) = rest.split_once(':').unwrap_or((rest, ""));
        let params: Value = match (name, arg) {
            ("saveCopy", fmt) => json!({"format": fmt}),
            ("find", "replace") => json!({"replace": true}),
            ("note", _) => json!({"threaded": false}),
            ("comment", _) => json!({"threaded": true}),
            ("about", tab) => json!({"tab": tab}),
            ("backstage", page) => json!({"page": page}),
            _ => json!({}),
        };
        let name = if name == "note" { "comment" } else { name };
        app.open_dialog(name, params);
    } else if id == "edit.copy" || id == "edit.cut" {
        app.copy_to_clipboard(ctx, id);
    } else if id == "edit.paste" {
        app.paste_from_clipboard();
    } else {
        app.run_or_alert(id, json!({}));
    }
}

/// The engine commands in the menus that cannot run now, from the command list.
fn disabled_now(app: &SheetApp) -> Vec<&'static str> {
    let wanted = command_ids();
    app.session.commands().into_iter().filter(|c| !c.enabled && wanted.contains(&c.id)).map(|c| c.id).collect()
}

/// Once a frame: installs the menu the first time, keeps the enabled states current, and runs what the top bar sent.
pub fn frame(app: &mut SheetApp, ctx: &egui::Context, viewport: egui::ViewportId) {
    let options = LayoutOptions::new(NAME);
    let clicks = STATE.with(|cell| {
        let mut cell = cell.borrow_mut();
        if cell.1.is_none() {
            if cell.0 {
                return Vec::new();
            }
            cell.0 = true;
            let disabled = disabled_now(app);
            let model = build(&disabled);
            let Some(native) = sankasi::install(ctx, &layout(&model, Target::Linux, &options).bar, "sankasi-spreadsheet") else { return Vec::new() };
            cell.1 = Some(Installed { native, model: Tracked::new(model), at: Instant::now(), disabled });
        }
        let Some(inst) = cell.1.as_mut() else { return Vec::new() };
        inst.native.poll(ctx);
        inst.native.set_gate(Gate::default());
        let clicks = inst.native.take_clicks(ctx);
        if inst.at.elapsed() >= Duration::from_millis(250) {
            inst.at = Instant::now();
            let disabled = disabled_now(app);
            if disabled != inst.disabled {
                inst.model = Tracked::new(build(&disabled));
                inst.disabled = disabled;
            }
        }
        let shown = &inst.model;
        inst.native.sync_with(shown, || layout(shown, Target::Linux, &options));
        clicks
    });
    for command in clicks {
        run(app, ctx, viewport, command.id.as_str());
    }
}
