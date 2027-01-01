//! The mid grey theme's own id.
//!
//! Until craft-libs#9481 the id `craft.artcraft` was the mid grey that DesignCraft shows by default. It is the
//! ArtCraft Launcher's navy look now, and the grey is `craft.pro-medium-gray`. What DesignCraft saved as
//! `craft.artcraft` before that moves to the grey's id once: its record ([`ThemeRecord`]) and its own entry in the
//! suite's selection. What all the Craft apps share, the suite's theme and its favourites, stays as it is.
//!
//! That it happened is a file of its own beside `ui.json` (a key of its own in a browser), not a field of `ui.json`:
//! an older DesignCraft writes that file without the fields it does not know, and the next start would then turn an
//! ArtCraft picked since the move grey.

use craft_theme::{SuiteChoice, ThemeId};
use craft_theme_store::SelectionChange;

use super::{ARTCRAFT, MEDIUM_GRAY, ThemeRecord, theme_id};

impl ThemeRecord {
    /// Moves the ids a version before the grey's own id saved. The own entry in the suite follows once the suite is
    /// read (`Appearance::carry_own`).
    pub fn move_gray(&mut self) {
        let own = self.app_theme.as_mut().map(|own| [&mut own.light, &mut own.dark]);
        let slots = [&mut self.theme_light, &mut self.theme_dark].into_iter().chain(own.into_iter().flatten());
        for id in slots.flatten().chain(&mut self.favorite_themes) {
            if id == ARTCRAFT {
                *id = MEDIUM_GRAY.to_owned();
            }
        }
        self.move_own = true;
    }

    /// A browser's stored record (JSON) with its ids moved. Text that doesn't read stays as it is.
    pub fn move_gray_in_json(json: &str) -> String {
        let moved = serde_json::from_str::<ThemeRecord>(json).ok().and_then(|mut record| {
            record.move_gray();
            serde_json::to_string(&record).ok()
        });
        moved.unwrap_or_else(|| json.to_owned())
    }
}

/// The change that moves `own`, DesignCraft's entry in the suite: empty when it doesn't name the old id.
pub(super) fn own_moved(own: &SuiteChoice) -> SelectionChange {
    let moved = |id: &Option<ThemeId>| id.as_ref().filter(|id| id.as_str() == ARTCRAFT).map(|_| theme_id(MEDIUM_GRAY));
    SelectionChange { theme_light: moved(&own.theme_light), theme_dark: moved(&own.theme_dark), ..SelectionChange::default() }
}

/// The file that says the ids have moved, in the folder of `ui.json`. The desktop app looks for it and writes it: this
/// crate reaches no files of its own (the engine's `file_guard` test).
pub const MARK: &str = "theme-ids-moved";

/// What [`MARK`] holds, for a person who opens it.
pub const MARK_TEXT: &str = "craft.artcraft is craft.pro-medium-gray\n";

/// Moves `record`, just read from `ui.json`, unless an earlier start has: `marked` is whether [`MARK`] is there.
pub fn move_once(record: &mut ThemeRecord, marked: bool) {
    if !marked {
        record.move_gray();
    }
}

/// Whether [`MARK`] may be written once `ui.json` is. Not while `record` still waits for the suite to move DesignCraft's
/// own entry there (a quit before the suite was read): the next start does that.
pub fn may_mark(record: &ThemeRecord) -> bool {
    !record.move_own
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
mod tests {
    use super::*;
    use crate::UiState;
    use crate::appearance::{Appearance, Scope, StoreScope, designcraft};
    use craft_theme::SystemAppearance;
    use std::path::Path;

    /// A settings folder with an older version's `ui.json`.
    fn folder(ui_json: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("a folder");
        std::fs::write(dir.path().join("ui.json"), ui_json).expect("ui.json");
        dir
    }

    /// Syncs until the suite has taken every change: it takes them one at a time.
    fn settle(appearance: &mut Appearance, record: &mut ThemeRecord) {
        for _ in 0..4 {
            appearance.sync(record, SystemAppearance::default());
        }
    }

    /// One run of DesignCraft over `dir`, with the suite's `appearance` as it was left: what the desktop app does at
    /// start, then `act`, then what it does at quit.
    fn run(dir: &Path, appearance: &mut Appearance, act: impl FnOnce(&mut Appearance, &mut ThemeRecord)) {
        let bytes = std::fs::read(dir.join("ui.json")).expect("ui.json");
        let mut ui = UiState::from_preferences_json(&bytes).expect("ui.json reads");
        move_once(&mut ui.theme, dir.join(MARK).exists());
        appearance.carried = false;
        settle(appearance, &mut ui.theme);
        act(appearance, &mut ui.theme);
        settle(appearance, &mut ui.theme);
        std::fs::write(dir.join("ui.json"), serde_json::to_vec(&ui).expect("JSON")).expect("ui.json");
        if may_mark(&ui.theme) {
            std::fs::write(dir.join(MARK), MARK_TEXT).expect("the mark");
        }
    }

    /// An older DesignCraft opens and saves: it writes `ui.json` whole, with `theme_dark` as it has it, and knows no mark.
    fn older_version_saves(dir: &Path, theme_dark: Option<&str>) {
        let mut ui = serde_json::json!({"brightness": "MediumDark", "themeMigrated": true});
        if let Some(id) = theme_dark {
            ui["themeDark"] = id.into();
        }
        std::fs::write(dir.join("ui.json"), ui.to_string()).expect("ui.json");
    }

    fn saved_dark(dir: &Path) -> Option<String> {
        let ui: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("ui.json")).expect("ui.json")).expect("JSON");
        ui["themeDark"].as_str().map(str::to_owned)
    }

    fn shown(appearance: &Appearance) -> (String, [u8; 3]) {
        let panel = appearance.look().tokens.panel;
        (appearance.look().theme.as_str().to_owned(), [panel.r(), panel.g(), panel.b()])
    }

    fn own_dark(appearance: &Appearance) -> Option<String> {
        appearance.client().accepted().entry(&StoreScope::App(designcraft())).theme_dark.map(|id| id.as_str().to_owned())
    }

    /// craft-libs' repin hold `artcraft-theme-id` names this test.
    #[test]
    fn a_saved_medium_gray_stays_gray_when_artcraft_turns_navy() {
        // Never chosen, chosen in the record, and DesignCraft's own choice in a suite that forgets it at quit.
        for saved in ["{}", r#"{"themeDark": "craft.artcraft"}"#, r#"{"appTheme": {"dark": "craft.artcraft"}, "favoriteThemes": ["craft.artcraft"]}"#]
        {
            let dir = folder(saved);
            let mut appearance = Appearance::memory();
            run(dir.path(), &mut appearance, |_, _| {});
            let (theme, [r, g, b]) = shown(&appearance);
            assert_eq!(theme, MEDIUM_GRAY, "{saved}");
            assert!(r == g && g == b, "{saved}: the panel has a hue: {r} {g} {b}");
            assert!(!appearance.client().accepted().favorites.contains(&theme_id(ARTCRAFT)), "{saved}: the favourite is the grey");
            assert!(appearance.client().accepted().suite.is_empty(), "{saved}: nothing goes to the suite");

            // An older version in between keeps the grey, and ArtCraft picked since the move stays navy after one.
            older_version_saves(dir.path(), saved_dark(dir.path()).as_deref());
            run(dir.path(), &mut appearance, |_, _| {});
            assert_eq!(shown(&appearance).0, MEDIUM_GRAY, "{saved}: after an older version");
            run(dir.path(), &mut appearance, |appearance, record| {
                appearance.pick(SelectionChange::theme_dark(theme_id(ARTCRAFT)), Scope::App, record);
            });
            older_version_saves(dir.path(), Some(ARTCRAFT));
            run(dir.path(), &mut appearance, |_, _| {});
            assert_eq!(shown(&appearance).0, ARTCRAFT, "{saved}: picked since");
        }
    }

    #[test]
    fn designcrafts_own_entry_moves_once_and_the_suites_choice_stays() {
        let old = || SelectionChange::theme_dark(theme_id(ARTCRAFT));
        let dir = folder("{}");
        let mut appearance = Appearance::memory();
        appearance.client_mut().change(StoreScope::Suite, old());
        appearance.client_mut().change(StoreScope::App(designcraft()), old());
        appearance.client_mut().favorite(theme_id(ARTCRAFT), true);
        settle(&mut appearance, &mut ThemeRecord::default());
        assert_eq!(own_dark(&appearance).as_deref(), Some(ARTCRAFT), "the suite has the old choice before the start");
        run(dir.path(), &mut appearance, |_, _| {});
        assert_eq!(own_dark(&appearance).as_deref(), Some(MEDIUM_GRAY), "This app keeps its grey");
        assert_eq!(shown(&appearance).0, MEDIUM_GRAY);
        let suite = appearance.client().accepted();
        assert_eq!(suite.suite.theme_dark, Some(theme_id(ARTCRAFT)), "All apps is not DesignCraft's to change");
        assert!(suite.favorites.contains(&theme_id(ARTCRAFT)), "nor are the favourites all apps share");

        // ArtCraft picked since is the navy look.
        run(dir.path(), &mut appearance, |appearance, record| {
            appearance.pick(old(), Scope::App, record);
        });
        assert_eq!(shown(&appearance).0, ARTCRAFT);
        run(dir.path(), &mut appearance, |_, _| {});
        assert_eq!(own_dark(&appearance).as_deref(), Some(ARTCRAFT));
    }

    /// A quit before the suite was read leaves no mark, so the next start still moves DesignCraft's own entry.
    #[test]
    fn the_move_waits_for_the_suite() {
        let mut record = ThemeRecord::default();
        move_once(&mut record, false);
        assert!(!may_mark(&record), "the suite has not been read");
        settle(&mut Appearance::memory(), &mut record);
        assert!(may_mark(&record), "the suite has the move");
    }
}
