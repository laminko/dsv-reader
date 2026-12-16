//! The command palette (⌘K): every toolbar, menu, and key action in one list that a search
//! narrows. gpui-kit's `Command` in a dialog; the rows use the toolbar's tokens and `.kbd` hints.

use crate::file::Theme;
use crate::grid::Tokens;
use crate::toolbar::{icon, kbd};
use crate::{CopyAs, Pane, Reader};
use gpui_kit::assets::IconName;
use gpui_kit::component::command::{Command, CommandGroup, CommandItem, CommandState};
use gpui_kit::component::{ActiveTheme as _, Disableable, WindowExt, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

type Run = fn(&mut Reader, &mut Window, &mut Context<Reader>);

/// The state that decides which rows show, and which are on or can run.
#[derive(Clone, Copy, Default)]
pub struct Facts {
    pub has: bool,
    pub viewer: bool,
    pub profile: bool,
    pub filters: bool,
    pub sorted: bool,
    pub dups: bool,
    pub all_shown: bool,
    pub zebra: bool,
    /// The Font button shows in the toolbar, not in the ⋯ menu: its popover can open.
    pub font_btn: bool,
    pub theme: Option<Theme>,
}

/// One palette row.
#[derive(Clone)]
pub struct Entry {
    pub label: &'static str,
    pub icon: IconName,
    pub keys: Option<&'static str>,
    pub words: &'static [&'static str],
    /// A toggle that is on: a check at the right end.
    pub on: bool,
    pub enabled: bool,
    pub run: Run,
}

fn entry(label: &'static str, icon: IconName, run: Run) -> Entry {
    Entry { label, icon, keys: None, words: &[], on: false, enabled: true, run }
}

impl Entry {
    fn keys(self, keys: &'static str) -> Self {
        Entry { keys: Some(keys), ..self }
    }
    fn words(self, words: &'static [&'static str]) -> Self {
        Entry { words, ..self }
    }
    fn on(self, on: bool) -> Self {
        Entry { on, ..self }
    }
    fn needs(self, ok: bool) -> Self {
        Entry { enabled: ok, ..self }
    }
}

fn theme(r: &mut Reader, th: Theme, window: &mut Window, cx: &mut Context<Reader>) {
    r.set_theme(th, window, cx);
}

/// The groups and their rows, for this state. Rows that cannot run show, dimmed, except the
/// "undo" rows (remove filters, clear the sort, show all rows), which show only when they apply.
pub fn groups(f: Facts) -> Vec<(&'static str, Vec<Entry>)> {
    let has = f.has;
    let file = vec![
        entry("Open…", IconName::FolderOpen, |r, w, cx| r.pick_file(w, cx)).keys("⌘O").words(&["file"]),
        entry("Parsing options…", IconName::SlidersHorizontal, |r, _, cx| r.show_pop("parse", cx)).words(&["delimiter", "header", "encoding", "qualifier"]),
        entry("Reset parsing to auto", IconName::RotateCcw, |r, w, cx| r.reset_opts(w, cx)).needs(has).words(&["delimiter", "encoding"]),
        entry("Save…", IconName::Save, |r, w, cx| r.ask_save(w, cx)).needs(has).words(&["write"]),
        entry("Export…", IconName::Download, |r, w, cx| r.start_export(w, cx)).keys("⌘S").needs(has).words(&["csv", "write"]),
    ];
    let mut find = vec![
        entry("Search", IconName::Search, |r, w, cx| r.search.update(cx, |s, cx| s.focus(w, cx))).keys("⌘F").needs(has).words(&["find"]),
        entry("Go to row", IconName::CornerDownLeft, |r, w, cx| r.goto.update(cx, |s, cx| s.focus(w, cx))).keys("⌘G").needs(has).words(&["jump", "line"]),
        entry("Add a filter", IconName::Funnel, |r, w, cx| r.add_filter(None, w, cx)).needs(has),
    ];
    if f.filters {
        find.push(entry("Remove all filters", IconName::FunnelX, |r, _, cx| r.clear_filters(cx)).words(&["clear"]));
    }
    if f.sorted {
        find.push(entry("Clear the sort", IconName::ArrowUpDown, |r, _, cx| r.clear_sort(cx)).words(&["order", "unsort"]));
    }
    if f.dups {
        find.push(entry("Show all rows", IconName::Rows3, |r, _, cx| r.clear_dups(cx)).words(&["duplicates"]));
    }
    let select = vec![
        entry("Select all", IconName::Rows3, |r, w, cx| r.select_all(w, cx)).keys("⌘A").needs(has),
        entry("Copy", IconName::Copy, |r, _, cx| r.copy(CopyAs::Text(false), cx)).keys("⌘C").needs(has).words(&["tsv"]),
        entry("Copy with column names", IconName::Copy, |r, _, cx| r.copy(CopyAs::Text(true), cx)).needs(has).words(&["header", "tsv"]),
        entry("Copy as SQL INSERT", IconName::Database, |r, _, cx| r.copy(CopyAs::Sql(false), cx)).needs(has),
        entry("Copy as SQL CREATE TABLE + INSERT", IconName::Database, |r, _, cx| r.copy(CopyAs::Sql(true), cx)).needs(has),
        entry("Clear the selection", IconName::X, |r, w, cx| r.clear_selection(w, cx)).keys("Esc").needs(has),
    ];
    let view = vec![
        entry("Record viewer", IconName::PanelRight, |r, _, cx| r.toggle_pane(Pane::Viewer, cx)).on(f.viewer).needs(has).words(&["pane", "cell"]),
        entry("Profile", IconName::ChartBar, |r, _, cx| r.toggle_pane(Pane::Profile, cx)).on(f.profile).needs(has).words(&["statistics", "pane"]),
        entry(if f.all_shown { "Hide all columns" } else { "Show all columns" }, IconName::Columns3, |r, _, cx| r.toggle_all_columns(cx)).needs(has),
        entry("Reset column order", IconName::Columns3, |r, _, cx| r.reset_columns(cx)).needs(has),
        entry("Zebra rows", IconName::Rows3, |r, _, cx| r.set_zebra(!r.settings.zebra, cx)).on(f.zebra),
        entry("Larger text", IconName::Plus, |r, _, cx| r.set_size(r.settings.size + 1.0, cx)).words(&["font", "size", "zoom"]),
        entry("Smaller text", IconName::Minus, |r, _, cx| r.set_size(r.settings.size - 1.0, cx)).words(&["font", "size", "zoom"]),
        entry("Font and size…", IconName::Type, |r, _, cx| r.show_pop("font", cx)).needs(f.font_btn).words(&["grid font"]),
        entry("Theme: System", IconName::Monitor, |r, w, cx| theme(r, Theme::System, w, cx)).on(f.theme == Some(Theme::System)).words(&["appearance"]),
        entry("Theme: Light", IconName::Sun, |r, w, cx| theme(r, Theme::Light, w, cx)).on(f.theme == Some(Theme::Light)).words(&["appearance"]),
        entry("Theme: Dark", IconName::Moon, |r, w, cx| theme(r, Theme::Dark, w, cx)).on(f.theme == Some(Theme::Dark)).words(&["appearance"]),
    ];
    let app = vec![entry("Quit DSV Reader", IconName::X, |_, _, cx| cx.quit()).keys("⌘Q")];
    vec![("File", file), ("Find", find), ("Select and copy", select), ("View", view), ("App", app)]
}

/// One row: the icon, the label, and the key or a check at the right end, in the toolbar's sizes.
fn row(e: &Entry, t: Tokens) -> Div {
    let color = if e.enabled { t.ink } else { t.muted };
    h_flex()
        .flex_1()
        .min_w_0()
        .gap(px(10.))
        .text_size(px(12.5))
        .text_color(color)
        .child(icon(e.icon, 15., t.muted))
        .child(div().flex_1().truncate().child(e.label))
        .when_some(e.keys, |d, k| d.child(kbd(k, t)))
        .when(e.on && e.keys.is_none(), |d| d.child(icon(IconName::Check, 14., t.accent)))
}

impl Reader {
    fn facts(&self, window: &Window) -> Facts {
        Facts {
            has: self.grid.is_some(),
            viewer: self.viewer,
            profile: self.profile,
            filters: !self.filters.is_empty(),
            sorted: !self.sort.is_empty(),
            dups: self.dups.is_some(),
            all_shown: self.grid.as_ref().is_some_and(|g| !g.hidden.contains(&true)),
            zebra: self.settings.zebra,
            font_btn: !self.overflowed(window).0.contains(&crate::toolbar::Tool::Font),
            theme: Some(self.settings.theme),
        }
    }

    /// ⌘K: the palette in a dialog. A row runs after the dialog closes, so a row that opens a
    /// dialog of its own (Save) or moves the focus (Search) keeps it.
    pub fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if window.has_active_dialog(cx) {
            return;
        }
        self.pop = None;
        let groups = groups(self.facts(window));
        let state = cx.new(|cx| CommandState::new(window, cx));
        let view = cx.entity();
        let st = state.clone();
        window.open_dialog(cx, move |d, _, cx| {
            let t = if cx.theme().is_dark() { Tokens::dark() } else { Tokens::light() };
            let mut cmd = Command::new(&st).placeholder("Type a command").bordered(false).max_h(px(420.));
            for (name, rows) in &groups {
                let mut g = CommandGroup::new().label(*name);
                for e in rows {
                    let shown = e.clone();
                    g = g.item(CommandItem::new().label(e.label).keywords(e.words.iter().copied()).disabled(!e.enabled).child(move |_, _| row(&shown, t)));
                }
                cmd = cmd.group(g);
            }
            let (groups, view) = (groups.clone(), view.clone());
            let cmd = cmd.on_confirm(move |at, window, cx| {
                let Some(run) = groups.get(at.section).and_then(|(_, rows)| rows.get(at.row)).map(|e| e.run) else { return };
                window.close_dialog(cx);
                view.update(cx, |r, cx| run(r, window, cx));
            });
            d.w(px(560.)).p_0().margin_top(px(80.)).close_button(false).child(cmd)
        });
        // The dialog took the focus: the search line gets it.
        window.defer(cx, move |window, cx| state.update(cx, |s, cx| s.focus(window, cx)));
    }

    /// Opens a toolbar popover by its id.
    fn show_pop(&mut self, id: &'static str, cx: &mut Context<Self>) {
        self.pop = Some(id);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::{Facts, groups};
    use crate::file::Theme;

    fn labels(f: Facts) -> Vec<&'static str> {
        groups(f).into_iter().flat_map(|(_, rows)| rows.into_iter().map(|e| e.label)).collect()
    }

    #[test]
    fn palette_rows_are_unique_and_follow_the_state() {
        let none = Facts { theme: Some(Theme::Dark), ..Facts::default() };
        let rows = groups(none);
        let all: Vec<_> = rows.iter().flat_map(|(_, r)| r.iter()).collect();
        let mut names = labels(none);
        let n = names.len();
        names.sort();
        names.dedup();
        assert_eq!((n, names.len()), (26, 26), "26 rows, no label twice");
        // With no file, 9 of 26 can run: Open, Parsing, Zebra, Larger, Smaller, 3 themes, Quit.
        let can: Vec<_> = all.iter().filter(|e| e.enabled).map(|e| e.label).collect();
        assert_eq!(can.len(), 9, "{can:?}");
        assert!(all.iter().any(|e| e.label == "Theme: Dark" && e.on));
        assert!(all.iter().all(|e| e.label == "Theme: Dark" || !e.on));
        // The undo rows show only when they apply.
        let busy = labels(Facts { has: true, filters: true, sorted: true, dups: true, all_shown: true, ..Facts::default() });
        assert_eq!(busy.len(), 29);
        for l in ["Remove all filters", "Clear the sort", "Show all rows", "Hide all columns"] {
            assert!(busy.contains(&l) && !labels(none).contains(&l), "{l}");
        }
    }
}
