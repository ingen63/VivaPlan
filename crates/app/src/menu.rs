//! Menus of the app: tables, «Zuletzt geöffnet», language, events (#170, #227).

use super::*;

/// A menu entry: id, key of the text table and keyboard shortcut (empty = none).
pub(crate) type Entry = (&'static str, &'static str, &'static str);

/// Separator in the menu tables.
pub(crate) const SEP: Entry = ("", "", "");

pub(crate) const FILE_MENU: [Entry; 8] = [
    ("new", "menu.file.new", "CmdOrCtrl+N"),
    ("open", "menu.file.open", "CmdOrCtrl+O"),
    SEP,
    ("save", "menu.file.save", "CmdOrCtrl+S"),
    ("saveas", "menu.file.saveAs", "CmdOrCtrl+Shift+S"),
    SEP,
    ("import", "menu.file.import", "CmdOrCtrl+I"),
    ("run", "menu.file.run", "CmdOrCtrl+Enter"),
];

/// #227: «Zuletzt geöffnet» follows the first entries of «Datei» («Neue Planung», «Öffnen…»).
pub(crate) const RECENT_AFTER: usize = 2;

/// #25: application-wide settings (limits for AHV payout, pension fund payout, maximum amount pillar 3a).
/// #59: on macOS in the application menu, on Windows and Linux at the end of «Datei».
pub(crate) const SETTINGS: Entry = ("settings", "menu.settings", "CmdOrCtrl+,");

/// Entries of the menu «Datei» per system (without «Beenden», which follows as a system entry).
pub(crate) fn file_entries() -> Vec<Entry> {
    let tail: &[Entry] = if cfg!(target_os = "macos") {
        &[]
    } else {
        &[SEP, SETTINGS]
    };
    FILE_MENU.iter().chain(tail).copied().collect()
}

pub(crate) const EDIT_MENU: [Entry; 3] = [
    ("undo", "menu.edit.undo", "CmdOrCtrl+Z"),
    ("redo", "menu.edit.redo", "CmdOrCtrl+Shift+Z"),
    SEP,
];

/// Id of the menu item «Beenden»; the app handles it itself (confirmation with unsaved changes).
pub(crate) const QUIT_ID: &str = "quit";

/// Own rows of the application menu (macOS): «Über» and «Einstellungen…» with separators; the rest are
/// system entries.
#[cfg(target_os = "macos")]
pub(crate) const APP_MENU: [Entry; 4] = [("about", "menu.about", ""), SEP, SETTINGS, SEP];

pub(crate) const FILE_TITLE: &str = "menu.file";
pub(crate) const QUIT_TEXT: &str = "menu.quit";
pub(crate) const EDIT_TITLE: &str = "menu.edit";
pub(crate) const VIEW_TITLE: &str = "menu.view";
pub(crate) const HELP_TITLE: &str = "menu.help";

/// #70/#71: «Willkommen …» opens the welcome dialog, «Erste Schritte» shows the checklist.
/// #237: «VivaPlan unterstützen…» opens the donation link in the browser, before «Über VivaPlan».
/// #240: «Einführungsvideos …» opens the dialog with the introductory videos, after «Erste Schritte».
/// #213: «Mit KI verbinden …» opens the setup instructions for AI programs, after the videos.
pub(crate) const HELP_MENU: [Entry; 11] = [
    ("helpctx", "menu.help.topic", "F1"),
    ("manual", "menu.help.manual", "CmdOrCtrl+Shift+/"),
    ("help", "menu.help.shortcuts", "CmdOrCtrl+/"),
    SEP,
    ("welcome", "menu.help.welcome", ""),
    ("steps", "menu.help.steps", ""),
    ("videos", "menu.help.videos", ""),
    ("connectai", "menu.help.connectAi", ""),
    SEP,
    ("support", "menu.help.support", ""),
    ("about", "menu.about", ""),
];

/// Builds a submenu from a table; `title` is already translated, the entries are translated into `lang`.
pub(crate) fn submenu<'a, R: Runtime>(
    app: &'a AppHandle<R>,
    lang: &str,
    title: &str,
    entries: &[Entry],
) -> tauri::Result<SubmenuBuilder<'a, R, AppHandle<R>>> {
    add_entries(SubmenuBuilder::new(app, title), app, lang, entries)
}

/// Adds the entries of a table to a submenu.
pub(crate) fn add_entries<'a, R: Runtime>(
    mut b: SubmenuBuilder<'a, R, AppHandle<R>>,
    app: &'a AppHandle<R>,
    lang: &str,
    entries: &[Entry],
) -> tauri::Result<SubmenuBuilder<'a, R, AppHandle<R>>> {
    for (id, key, accel) in entries {
        if id.is_empty() {
            b = b.separator();
            continue;
        }
        let mut item = MenuItemBuilder::with_id(*id, i18n::tr(lang, key));
        if !accel.is_empty() {
            item = item.accelerator(*accel);
        }
        b = b.item(&item.build(app)?);
    }
    Ok(b)
}

/// Prefix of the ids of the entries in «Datei → Zuletzt geöffnet»; the user interface opens them (`recent-<index>`).
pub(crate) const RECENT_ID: &str = "recent-";
/// Id of «Liste löschen» in «Zuletzt geöffnet»; the app handles it itself.
pub(crate) const RECENT_CLEAR_ID: &str = "recent-clear";
/// Id of the disabled entry «Keine Einträge».
pub(crate) const RECENT_EMPTY_ID: &str = "recent-none";

/// #227/AK1, AK5: entries of «Datei → Zuletzt geöffnet»: the plans (most recent first), then a separator (empty
/// id) and «Liste löschen»; without plans only the disabled entry «Keine Einträge». (id, text, enabled)
pub(crate) fn recent_entries(lang: &str, list: &[String]) -> Vec<(String, String, bool)> {
    if list.is_empty() {
        return vec![(RECENT_EMPTY_ID.into(), i18n::tr(lang, "menu.file.recentEmpty"), false)];
    }
    recent::labels(list)
        .into_iter()
        .enumerate()
        .map(|(i, text)| (format!("{RECENT_ID}{i}"), text, true))
        .chain([
            (String::new(), String::new(), false),
            (RECENT_CLEAR_ID.into(), i18n::tr(lang, "menu.file.recentClear"), true),
        ])
        .collect()
}

/// Submenu «Zuletzt geöffnet».
pub(crate) fn recent_menu<R: Runtime>(app: &AppHandle<R>, lang: &str, list: &[String]) -> tauri::Result<Submenu<R>> {
    let mut b = SubmenuBuilder::new(app, i18n::tr(lang, "menu.file.recent"));
    for (id, text, enabled) in recent_entries(lang, list) {
        b = if id.is_empty() {
            b.separator()
        } else {
            b.item(&MenuItemBuilder::with_id(id, text).enabled(enabled).build(app)?)
        };
    }
    b.build()
}

/// Prefix of the ids of the entries in «Ansicht → Sprache»; the user interface handles them (`language-<choice>`).
pub(crate) const LANGUAGE_ID: &str = "language-";

/// #170/AK9: entries of «Ansicht → Sprache»: «wie System» and the available languages, each named in its own
/// language; the active choice is checked. (id, text, checked)
pub(crate) fn language_entries(lang: &str, choice: &str) -> Vec<(String, String, bool)> {
    std::iter::once((i18n::SYSTEM.to_string(), i18n::tr(lang, "language.system")))
        .chain(i18n::languages())
        .map(|(code, text)| (format!("{LANGUAGE_ID}{code}"), text, code == choice))
        .collect()
}

/// Submenu «Sprache» with check marks.
pub(crate) fn language_menu<R: Runtime>(app: &AppHandle<R>, lang: &str, choice: &str) -> tauri::Result<Submenu<R>> {
    let mut b = SubmenuBuilder::new(app, i18n::tr(lang, "menu.view.language"));
    for (i, (id, text, checked)) in language_entries(lang, choice).into_iter().enumerate() {
        if i == 1 {
            b = b.separator();
        }
        b = b.item(&CheckMenuItemBuilder::with_id(id, text).checked(checked).build(app)?);
    }
    b.build()
}

/// Menu with the usual keyboard shortcuts, in the language `lang`; `choice` is checked in «Ansicht → Sprache»,
/// `recent` fills «Datei → Zuletzt geöffnet» (#227). Own entries report to the user interface as event «menu» with
/// their id; cut, copy and paste are handled by the system.
pub(crate) fn menu<R: Runtime>(
    app: &AppHandle<R>,
    lang: &str,
    choice: &str,
    recent: &[String],
) -> tauri::Result<Menu<R>> {
    let tr = |key: &str| i18n::tr(lang, key);
    let quit = MenuItemBuilder::with_id(QUIT_ID, tr(QUIT_TEXT))
        .accelerator("CmdOrCtrl+Q")
        .build(app)?;
    let entries = file_entries();
    let (head, tail) = entries.split_at(RECENT_AFTER);
    let file = submenu(app, lang, &tr(FILE_TITLE), head)?.item(&recent_menu(app, lang, recent)?);
    let file = add_entries(file, app, lang, tail)?;
    #[cfg(not(target_os = "macos"))]
    let file = file.separator().item(&quit).build()?;
    #[cfg(target_os = "macos")]
    let file = file.build()?;
    let edit = submenu(app, lang, &tr(EDIT_TITLE), &EDIT_MENU)?
        .cut()
        .copy()
        .paste()
        .select_all()
        .build()?;
    let view = SubmenuBuilder::new(app, tr(VIEW_TITLE))
        .item(&language_menu(app, lang, choice)?)
        .build()?;
    let help = submenu(app, lang, &tr(HELP_TITLE), &HELP_MENU)?.build()?;
    #[cfg(target_os = "macos")]
    {
        let app_menu = submenu(app, lang, PRODUCT, &APP_MENU)?
            .hide()
            .hide_others()
            .show_all()
            .separator()
            .item(&quit)
            .build()?;
        Menu::with_items(app, &[&app_menu, &file, &edit, &view, &help])
    }
    #[cfg(not(target_os = "macos"))]
    Menu::with_items(app, &[&file, &edit, &view, &help])
}

/// #170/AK2: language of the operating system, but only at the very first start (no settings file yet, see #70).
/// Later the user interface takes the languages of the web view for the choice «wie System».
#[tauri::command]
pub(crate) async fn first_start_language<R: Runtime>(app: AppHandle<R>) -> Result<Option<String>, String> {
    let data = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(first_start_language_in(&data, i18n::system_language))
}

pub(crate) fn first_start_language_in(data_dir: &Path, system: impl FnOnce() -> String) -> Option<String> {
    (!data_dir.join(SETTINGS_FILE).exists()).then(system)
}

/// Marker: the native menu is installed (real application, not the tests with the mock runtime).
pub(crate) struct MenuInstalled;

/// #170/AK3, AK9: the user interface reports language and choice after every change (settings or menu
/// «Ansicht → Sprache»); file dialogs and menus follow at once.
#[tauri::command]
pub(crate) async fn set_menu_language<R: Runtime>(
    app: AppHandle<R>,
    ui: State<'_, i18n::UiLanguage>,
    language: String,
    choice: String,
) -> Result<(), String> {
    ui.set(&language, &choice);
    refresh_menu(&app);
    Ok(())
}

/// Builds the menu again (language, choice, recent plans), like after a change of language (#170) or of the recent
/// plans (#227); only in the real application with an installed menu.
pub(crate) fn refresh_menu<R: Runtime>(app: &AppHandle<R>) {
    if app.try_state::<MenuInstalled>().is_none() {
        return;
    }
    let ui = app.state::<i18n::UiLanguage>();
    let (handle, lang, choice, recent) = (app.clone(), ui.language(), ui.choice(), recent_plans(app));
    let _ = app.run_on_main_thread(move || {
        if let Ok(m) = menu(&handle, &lang, &choice, &recent) {
            let _ = handle.set_menu(m);
        }
    });
}

/// Language of the menus at the start, before the user interface reports its own: the saved choice, otherwise the
/// language of the operating system.
pub(crate) fn startup_language(data_dir: &Path) -> i18n::UiLanguage {
    let settings = read_settings(data_dir);
    i18n::startup(
        settings.get(i18n::SETTING).and_then(Value::as_str),
        i18n::system_language,
    )
}

/// Reports a menu click as event «menu» with the id of the entry to the user interface.
pub(crate) fn forward_menu_event<R: Runtime>(app: &AppHandle<R>, ev: MenuEvent) {
    if ev.id().0 == QUIT_ID {
        return quit_from_menu(app);
    }
    if ev.id().0 == RECENT_CLEAR_ID {
        return clear_recent(app);
    }
    let _ = app.emit("menu", ev.id().0.as_str());
}

/// #227/AK5: «Liste löschen» empties «Zuletzt geöffnet».
pub(crate) fn clear_recent<R: Runtime>(app: &AppHandle<R>) {
    if let Ok(data) = app.path().app_data_dir() {
        change_recent(&data, |_| Vec::new());
    }
    refresh_menu(app);
}

/// Sets the menu and menu events; needs the main thread of the operating system and is therefore only active in
/// the real application (not in the tests with the mock runtime).
pub(crate) fn install_menu<R: Runtime>(app: &mut tauri::App<R>) -> Result<(), Box<dyn std::error::Error>> {
    let ui = app.state::<i18n::UiLanguage>();
    if let Ok(data) = app.path().app_data_dir() {
        let start = startup_language(&data);
        ui.set(&start.language(), &start.choice());
    }
    let m = menu(app.handle(), &ui.language(), &ui.choice(), &recent_plans(app.handle()))?;
    app.set_menu(m)?;
    app.manage(MenuInstalled);
    app.on_menu_event(forward_menu_event);
    Ok(())
}
