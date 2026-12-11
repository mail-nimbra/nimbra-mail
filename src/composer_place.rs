//! Where the composer opens, as it was last left: a reply under its conversation or
//! floating (the pop-out button), and the floating card where it was last moved or
//! resized. Kept next to the settings.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ComposerPlace {
    /// A reply or forward opens floating instead of under its conversation.
    pub reply_floats: bool,
    /// The floating card as last left: x, y, width and height, in window points.
    pub card: Option<(f32, f32, f32, f32)>,
}

impl ComposerPlace {
    /// The card as last left, kept inside a window `viewport` wide and tall and no smaller
    /// than `min`.
    pub fn card_in(&self, viewport: (f32, f32), min: (f32, f32)) -> Option<(f32, f32, f32, f32)> {
        let (x, y, w, h) = self.card?;
        let fit = |length: f32, room: f32, min: f32| length.min(room).max(min);
        let (w, h) = (fit(w, viewport.0, min.0), fit(h, viewport.1, min.1));
        let x = x.min(viewport.0 - w).max(0.);
        let y = y.min(viewport.1 - h).max(0.);
        Some((x, y, w, h))
    }
}

fn path() -> Option<std::path::PathBuf> {
    crate::folders::data_file("composer.json")
}

pub fn load() -> ComposerPlace {
    crate::window_frame::kept()
        .then(path)
        .flatten()
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Blocking: call it off the main thread.
pub fn save(place: ComposerPlace) {
    let Some(path) = path().filter(|_| crate::window_frame::kept()) else {
        return;
    };
    let partial = path.with_extension("json.partial");
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| serde_json::to_vec(&place).map_err(std::io::Error::other))
        .and_then(|json| std::fs::write(&partial, json))
        .and_then(|()| std::fs::rename(&partial, &path));
    if written.is_err() {
        eprintln!("nimbra: could not save where the composer opens");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_file_docks_replies_where_they_always_were() {
        let none: ComposerPlace = serde_json::from_str("{}").unwrap();
        assert_eq!(none, ComposerPlace::default());
        assert!(!none.reply_floats);
        assert_eq!(none.card_in((1200., 800.), (460., 320.)), None);
    }

    #[test]
    fn the_card_comes_back_inside_a_smaller_window() {
        let place = ComposerPlace {
            reply_floats: true,
            card: Some((900., 500., 700., 600.)),
        };
        // Room for it: where it was left.
        assert_eq!(
            place.card_in((1800., 1200.), (460., 320.)),
            Some((900., 500., 700., 600.))
        );
        // A smaller window: moved in, and no larger than the window.
        assert_eq!(
            place.card_in((1000., 500.), (460., 320.)),
            Some((300., 0., 700., 500.))
        );
        // Smaller than the card's least size: the least size, at the top left.
        assert_eq!(
            place.card_in((400., 300.), (460., 320.)),
            Some((0., 0., 460., 320.))
        );
    }
}
