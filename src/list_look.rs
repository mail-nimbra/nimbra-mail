//! How the message list is laid out (Settings › Appearance): beside the reading pane or
//! across the window (no split), how tall its rows are, and whether the inbox lists its
//! starred threads first. Kept next to the settings.

use serde::{Deserialize, Serialize};

/// How tall a list row is: Default has the sender above the subject. Comfortable and
/// Compact bring them closer beside the reading pane, and put a row on one line with no
/// split (`RowText::with_density`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    #[default]
    Default,
    Comfortable,
    Compact,
}

impl Density {
    pub const ALL: [Density; 3] = [Density::Default, Density::Comfortable, Density::Compact];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ListLook {
    /// The list across the window; an opened conversation takes its place until Esc.
    pub no_split: bool,
    pub density: Density,
    /// Inbox type: the inbox's starred threads in a section of their own, above the rest.
    pub starred_first: bool,
}

fn path() -> Option<std::path::PathBuf> {
    crate::folders::data_file("list.json")
}

pub fn load() -> ListLook {
    crate::window_frame::kept()
        .then(path)
        .flatten()
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Blocking: call it off the main thread.
pub fn save(look: ListLook) {
    let Some(path) = path().filter(|_| crate::window_frame::kept()) else {
        return;
    };
    let partial = path.with_extension("json.partial");
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| serde_json::to_vec(&look).map_err(std::io::Error::other))
        .and_then(|json| std::fs::write(&partial, json))
        .and_then(|()| std::fs::rename(&partial, &path));
    if written.is_err() {
        eprintln!("nimbra: could not save the list's layout");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_or_older_file_reads_as_the_split_list() {
        let none: ListLook = serde_json::from_str("{}").unwrap();
        assert_eq!(none, ListLook::default());
        assert!(!none.no_split);
        let kept: ListLook =
            serde_json::from_str(r#"{"no_split":true,"density":"compact"}"#).unwrap();
        assert!(kept.no_split);
        assert_eq!(kept.density, Density::Compact);
        assert!(!kept.starred_first);
    }
}
