//! The line below Inbox Zero's horizon when there is nothing to undo: a new one each day,
//! through a year of them. Some quiet, some silly, some borrowed from people who said it
//! first (only quotes whose wording and author are well documented).

use chrono::{Datelike, NaiveDate};
use gpui::SharedString;

/// How many lines there are: `inspiration-1` … `inspiration-365` in
/// `locales/<id>/inspiration.ftl`, one for each day of a year. They follow each other day
/// by day and come round again after 365 days; as 365 is not a multiple of seven, a line
/// lands on a different weekday each year.
const DAYS: usize = 365;

/// A quote and its author apart: `“Less is more.” Mies` is (`“Less is more.”`, `Mies`).
/// Any other line is itself, with no author.
pub fn split(line: &str) -> (&str, Option<&str>) {
    if line.starts_with('“')
        && let Some(end) = line.rfind('”')
    {
        let (quote, rest) = line.split_at(end + '”'.len_utf8());
        let author = rest.trim();
        if !author.is_empty() {
            return (quote, Some(author));
        }
    }
    (line, None)
}

/// The day's line, in the language shown.
pub fn line_for(day: NaiveDate) -> SharedString {
    crate::i18n::lookup(&key(index(day)), None)
}

/// Which line `day` shows, 0 to 364.
fn index(day: NaiveDate) -> usize {
    day.num_days_from_ce().rem_euclid(DAYS as i32) as usize
}

/// The message holding line `index` (0-based): `inspiration-1` … `inspiration-365`.
fn key(index: usize) -> String {
    format!("inspiration-{}", index + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Language;

    /// Every line, in English.
    fn english() -> Vec<SharedString> {
        crate::i18n::set(Language::English);
        (0..DAYS)
            .map(|index| crate::i18n::lookup(&key(index), None))
            .collect()
    }

    #[test]
    fn english_has_every_line() {
        for (index, line) in english().iter().enumerate() {
            assert_ne!(line.as_ref(), key(index), "no English for {}", key(index));
        }
        // And nothing past the last day.
        crate::i18n::set(Language::English);
        assert_eq!(crate::i18n::lookup(&key(DAYS), None).as_ref(), key(DAYS));
    }

    #[test]
    fn every_line_gets_its_day_before_any_comes_back() {
        crate::i18n::set(Language::English);
        let first = NaiveDate::from_ymd_opt(2026, 12, 25).expect("a real date");
        let shown: Vec<_> = first.iter_days().take(DAYS).map(line_for).collect();
        let distinct: std::collections::HashSet<_> = shown.iter().collect();
        assert_eq!(distinct.len(), DAYS);
        let again = first + chrono::Days::new(DAYS as u64);
        assert_eq!(line_for(again), shown[0]);
    }

    #[test]
    fn a_quote_and_its_author_come_apart() {
        assert_eq!(
            split("“Less is more.” Ludwig Mies van der Rohe"),
            ("“Less is more.”", Some("Ludwig Mies van der Rohe"))
        );
        assert_eq!(
            split("Learn the name of one tree on your street."),
            ("Learn the name of one tree on your street.", None)
        );
        // A line that only uses quotation marks is not a quote with an author.
        assert_eq!(split("“Be curious.”"), ("“Be curious.”", None));
    }

    #[test]
    fn every_line_fits_and_reads_cleanly() {
        for line in english() {
            assert!(!line.is_empty() && line.chars().count() <= 64, "{line}");
            // Typographic quotes and apostrophes, and no dashes for pauses.
            assert!(!line.contains(['\'', '"', '—', '–']), "{line}");
            // A line that opens a quote gives its author after it.
            if line.starts_with('“') {
                assert!(split(&line).1.is_some(), "{line}");
            }
        }
    }
}
