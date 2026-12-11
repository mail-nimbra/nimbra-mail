//! The sidebar's counts kept in step with the lists. What the user does here moves them at
//! once, as it moves the rows (`moves`); a mailbox listed whole is counted from its rows
//! (`listed`); and the server's own numbers, which correct what changed elsewhere, are taken
//! only when they are newer than the last change made here (`Tally`).

use std::collections::HashMap;

use crate::data::Mail;
use crate::mail::Change;

/// The sidebar counts of one account, by label id: (unread threads in the inbox that carry
/// the label, every thread for Drafts; Spam's unread threads, which are never in the inbox).
pub type Counts = HashMap<String, (u32, u32)>;

/// When each account's counts were last changed here, so that an answer to a count asked
/// for before that is dropped: it is older than what the sidebar shows.
#[derive(Default)]
pub struct Tally {
    serial: u64,
    touched: HashMap<String, u64>,
}

impl Tally {
    /// Taken when the counts are asked for, and handed to `fresh` with the answer.
    pub fn stamp(&self) -> u64 {
        self.serial
    }

    /// `account`'s counts were changed here, or a change of its own was settled by the
    /// server: answers to counts asked for before now are old.
    pub fn touch(&mut self, account: &str) {
        self.serial += 1;
        self.touched.insert(account.to_string(), self.serial);
    }

    /// The account is gone (removed, signed out): its changes no longer hold answers up.
    pub fn forget(&mut self, account: &str) {
        self.touched.remove(account);
    }

    /// Whether an answer for `account` asked for at `stamp` may be taken.
    pub fn fresh(&self, account: &str, stamp: u64) -> bool {
        self.touched.get(account).is_none_or(|at| *at <= stamp)
    }
}

/// What `change` to a thread does to its account's counts: (label id, unread, total), each
/// +1 or -1. `inbox`: it is in the inbox now (before the change). `folders`: the account is
/// on its own servers (IMAP, JMAP), where each folder counts its own unread threads.
pub fn moves(
    labels: &[String],
    unread: bool,
    inbox: bool,
    folders: bool,
    change: Change,
) -> Vec<(String, i32, i32)> {
    let draft = labels.iter().any(|l| l == "DRAFT");
    let spam = labels.iter().any(|l| l == "SPAM");
    let mut moves = Vec::new();
    // Every unread count is of the inbox, so a thread counts in its inbox and each of its
    // labels only while it is both unread and there.
    let in_labels = |delta: i32, moves: &mut Vec<(String, i32, i32)>| {
        for label in labels {
            if !matches!(label.as_str(), "INBOX" | "UNREAD" | "DRAFT" | "SPAM") {
                moves.push((label.clone(), delta, 0));
            }
        }
    };
    let unread_in = |delta: i32, moves: &mut Vec<(String, i32, i32)>| {
        moves.push(("INBOX".to_string(), delta, 0));
        in_labels(delta, moves);
    };
    match change {
        Change::Archive | Change::Trash | Change::Spam => {
            if unread && inbox {
                unread_in(-1, &mut moves);
            }
        }
        Change::Unarchive | Change::Untrash | Change::NotSpam => {
            // Back in the inbox: Unarchive puts it there, the others where it was.
            let back = change == Change::Unarchive || inbox;
            if unread && back {
                unread_in(1, &mut moves);
            }
        }
        Change::MarkRead if unread && inbox => unread_in(-1, &mut moves),
        Change::MarkUnread if !unread && inbox => unread_in(1, &mut moves),
        // A folder's own count: read or unread outside the inbox, it moves at once too.
        Change::MarkRead if unread && folders => in_labels(-1, &mut moves),
        Change::MarkUnread if !unread && folders => in_labels(1, &mut moves),
        _ => {}
    }
    // Spam counts its unread threads: one goes in or out with Spam and Not spam (or Trash,
    // or Archive, from there), and is read or unread there.
    let spam_unread = |delta: i32| ("SPAM".to_string(), delta, 0);
    match change {
        Change::Spam if unread && !spam => moves.push(spam_unread(1)),
        Change::NotSpam | Change::Trash | Change::Archive if unread && spam => {
            moves.push(spam_unread(-1))
        }
        Change::MarkRead if unread && spam => moves.push(spam_unread(-1)),
        Change::MarkUnread if !unread && spam => moves.push(spam_unread(1)),
        _ => {}
    }
    // Drafts counts every thread: in Trash or Spam it is not there.
    match change {
        Change::Trash | Change::Spam if draft => moves.push(("DRAFT".to_string(), 0, -1)),
        Change::Untrash | Change::NotSpam if draft => moves.push(("DRAFT".to_string(), 0, 1)),
        _ => {}
    }
    moves
}

/// What `change` to a thread does to its account's unread outside the inbox (the badge's
/// Count: All folders, `listing::unread_elsewhere`): -1, 0 or +1. Counted there while it is
/// unread, in one of the user's own folders or labels, and not in the inbox, Spam or Trash.
/// `inbox`: it is in the inbox now (before the change). `folders`: the account keeps each
/// message in one folder (IMAP, JMAP), so archiving moves it out of the user's folder; on
/// Gmail it keeps its labels and so is counted from then.
pub fn elsewhere(
    labels: &[String],
    unread: bool,
    inbox: bool,
    folders: bool,
    change: Change,
) -> i32 {
    let own = labels.iter().any(|l| own_label(l));
    let away = labels.iter().any(|l| l == "SPAM" || l == "TRASH");
    let before = own && unread && !inbox && !away;
    let after = match change {
        Change::MarkRead | Change::Unarchive | Change::Trash | Change::Spam => false,
        Change::MarkUnread => own && !inbox && !away,
        Change::Archive => !folders && own && unread && !away,
        // Back where it was, its labels with it.
        Change::Untrash | Change::NotSpam => own && unread && !inbox,
        Change::Star | Change::Unstar => before,
    };
    i32::from(after) - i32::from(before)
}

/// One of the user's own labels or folders, not one the mail server keeps for itself.
fn own_label(id: &str) -> bool {
    !matches!(
        id,
        "INBOX" | "UNREAD" | "DRAFT" | "SPAM" | "TRASH" | "SENT" | "STARRED" | "IMPORTANT" | "CHAT"
    ) && !id.starts_with("CATEGORY_")
}

/// An account's counts as the server found them (`found`, for the mailboxes asked about)
/// put where the sidebar reads them: the account shown's merged into `counts`, so its
/// labels' counts, not asked about, stay; another's in place of what it had. An empty
/// answer (it failed) changes nothing.
pub fn keep(
    shown: &str,
    account: &str,
    found: Counts,
    counts: &mut Counts,
    others: &mut HashMap<String, Counts>,
) {
    if found.is_empty() {
        return;
    }
    if account == shown {
        counts.extend(found);
    } else {
        others.insert(account.to_string(), found);
    }
}

/// Moves one count, never below zero. A count not known yet stays unknown.
pub fn shift(counts: &mut Counts, label: &str, unread: i32, total: i32) {
    if let Some((u, t)) = counts.get_mut(label) {
        *u = u.saturating_add_signed(unread);
        *t = t.saturating_add_signed(total);
    }
}

/// A mailbox listed whole, counted from its rows: every row for Drafts (`total`), else the
/// unread ones in the inbox (`in_inbox`: a label's list has archived threads too).
pub fn listed<'a>(rows: impl IntoIterator<Item = &'a Mail>, total: bool, in_inbox: bool) -> u32 {
    let count = rows
        .into_iter()
        .filter(|m| total || (m.unread && (!in_inbox || m.labels.iter().any(|l| l == "INBOX"))))
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// Sets a count found from a list. Whether it changed.
pub fn set(counts: &mut Counts, label: &str, total: bool, value: u32) -> bool {
    let entry = counts.entry(label.to_string()).or_insert((0, 0));
    let slot = if total { &mut entry.1 } else { &mut entry.0 };
    let changed = *slot != value;
    *slot = value;
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|s| s.to_string()).collect()
    }

    fn row(unread: bool, ids: &[&str]) -> Mail {
        Mail {
            row: crate::data::Row {
                unread,
                labels: labels(ids),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn an_answer_asked_for_before_a_change_here_is_dropped() {
        let mut tally = Tally::default();
        let before = tally.stamp();
        assert!(tally.fresh("a", before));
        tally.touch("a");
        // Asked before the change: older than the sidebar.
        assert!(!tally.fresh("a", before));
        // Another account's answer is not held up by it.
        assert!(tally.fresh("b", before));
        // Asked after it: taken.
        let after = tally.stamp();
        assert!(tally.fresh("a", after));
        tally.touch("b");
        assert!(tally.fresh("a", after));
        assert!(!tally.fresh("b", after));
    }

    #[test]
    fn trashing_a_draft_takes_it_off_drafts_and_undo_puts_it_back() {
        let draft = labels(&["DRAFT"]);
        let out = moves(&draft, false, false, false, Change::Trash);
        assert_eq!(out, vec![("DRAFT".to_string(), 0, -1)]);
        let back = moves(&draft, false, false, false, Change::Untrash);
        assert_eq!(back, vec![("DRAFT".to_string(), 0, 1)]);
        let mut counts = Counts::from([("DRAFT".to_string(), (0, 2))]);
        for _ in 0..2 {
            for (label, u, t) in &out {
                shift(&mut counts, label, *u, *t);
            }
        }
        assert_eq!(counts["DRAFT"], (0, 0));
        // Never below zero.
        for (label, u, t) in &out {
            shift(&mut counts, label, *u, *t);
        }
        assert_eq!(counts["DRAFT"], (0, 0));
        for (label, u, t) in &back {
            shift(&mut counts, label, *u, *t);
        }
        assert_eq!(counts["DRAFT"], (0, 1));
    }

    #[test]
    fn spam_counts_its_unread_threads_in_and_out() {
        let inbox = labels(&["INBOX", "UNREAD", "Label_7"]);
        let spam = labels(&["SPAM", "UNREAD"]);
        let has = |moves: &[(String, i32, i32)], want: (&str, i32)| {
            moves.iter().any(|(l, u, _)| l == want.0 && *u == want.1)
        };
        // Marked spam from the inbox: out of the inbox and its labels, into Spam.
        let out = moves(&inbox, true, true, false, Change::Spam);
        assert!(has(&out, ("INBOX", -1)) && has(&out, ("Label_7", -1)));
        assert!(has(&out, ("SPAM", 1)));
        // A read one moves nothing in Spam.
        assert!(!has(
            &moves(&inbox, false, true, false, Change::Spam),
            ("SPAM", 1)
        ));
        // Not spam, deleted or archived from there, read or unread there.
        for change in [
            Change::NotSpam,
            Change::Trash,
            Change::Archive,
            Change::MarkRead,
        ] {
            assert_eq!(
                moves(&spam, true, false, false, change),
                [("SPAM".to_string(), -1, 0)]
            );
        }
        assert_eq!(
            moves(&spam, false, false, false, Change::MarkUnread),
            [("SPAM".to_string(), 1, 0)]
        );
        // Starring there changes no count.
        assert!(moves(&spam, true, false, false, Change::Star).is_empty());
    }

    #[test]
    fn an_unread_inbox_thread_leaving_takes_its_labels_counts_down() {
        let ids = labels(&["INBOX", "UNREAD", "CATEGORY_UPDATES", "Label_7"]);
        let out = moves(&ids, true, true, false, Change::Archive);
        assert_eq!(
            out,
            vec![
                ("INBOX".to_string(), -1, 0),
                ("CATEGORY_UPDATES".to_string(), -1, 0),
                ("Label_7".to_string(), -1, 0),
            ]
        );
        // Undo is the same, the other way.
        let back = moves(&ids, true, true, false, Change::Unarchive);
        assert!(
            back.iter()
                .zip(&out)
                .all(|(b, o)| b.0 == o.0 && b.1 == -o.1)
        );
        // Read already, or not in the inbox: no unread count moves.
        assert!(moves(&ids, false, true, false, Change::Archive).is_empty());
        assert!(moves(&labels(&["Label_7"]), true, false, false, Change::Trash).is_empty());
        // Marking read and unread.
        assert_eq!(moves(&ids, true, true, false, Change::MarkRead).len(), 3);
        assert!(moves(&ids, false, true, false, Change::MarkRead).is_empty());
        assert_eq!(moves(&ids, false, true, false, Change::MarkUnread)[0].1, 1);
        // Starring changes no count.
        assert!(moves(&ids, true, true, false, Change::Star).is_empty());
    }

    #[test]
    fn a_folder_thread_read_or_unread_moves_its_folders_count_on_own_servers() {
        let ids = labels(&["Receipts", "SENT"]);
        assert_eq!(
            moves(&ids, true, false, true, Change::MarkRead),
            [("Receipts".to_string(), -1, 0), ("SENT".to_string(), -1, 0)]
        );
        assert_eq!(moves(&ids, false, false, true, Change::MarkUnread)[0].1, 1);
        // Already read, or Gmail (whose labels count only the inbox): none moves.
        assert!(moves(&ids, false, false, true, Change::MarkRead).is_empty());
        assert!(moves(&ids, true, false, false, Change::MarkRead).is_empty());
        // In the inbox, the inbox and its folders move once each.
        let inbox = labels(&["INBOX", "Receipts"]);
        assert_eq!(moves(&inbox, true, true, true, Change::MarkRead).len(), 2);
    }

    #[test]
    fn the_unread_in_the_users_own_labels_and_out_of_the_inbox_move_at_once() {
        let work = labels(&["Label_1", "UNREAD"]);
        let delta = |labels: &[String], unread, inbox, folders, change| {
            elsewhere(labels, unread, inbox, folders, change)
        };
        // Read and unread where it is counted.
        assert_eq!(delta(&work, true, false, false, Change::MarkRead), -1);
        assert_eq!(delta(&work, false, false, false, Change::MarkUnread), 1);
        // Already read, or in the inbox (counted there): nothing.
        assert_eq!(delta(&work, false, false, false, Change::MarkRead), 0);
        assert_eq!(delta(&work, true, true, false, Change::MarkRead), 0);
        // Gmail: archiving an unread labelled inbox thread leaves it in its label, counted
        // now; on one-folder servers it goes to Archive, not counted.
        assert_eq!(delta(&work, true, true, false, Change::Archive), 1);
        assert_eq!(delta(&work, true, true, true, Change::Archive), 0);
        assert_eq!(delta(&work, true, false, true, Change::Archive), -1);
        // Moved to the inbox, Trash or Spam: no longer counted; back from Trash: again.
        assert_eq!(delta(&work, true, false, false, Change::Unarchive), -1);
        assert_eq!(delta(&work, true, false, false, Change::Trash), -1);
        assert_eq!(delta(&work, true, false, false, Change::Spam), -1);
        let binned = labels(&["Label_1", "TRASH"]);
        assert_eq!(delta(&binned, true, false, false, Change::Untrash), 1);
        // Stars change nothing; nor does anything to a thread with none of the user's labels.
        assert_eq!(delta(&work, true, false, false, Change::Star), 0);
        let system = labels(&["CATEGORY_UPDATES", "IMPORTANT", "STARRED"]);
        assert_eq!(delta(&system, true, false, false, Change::MarkRead), 0);
        assert_eq!(delta(&system, false, false, false, Change::MarkUnread), 0);
    }

    #[test]
    fn the_shown_accounts_counts_are_merged_and_anothers_replaced() {
        let mut counts = Counts::from([
            ("DRAFT".to_string(), (0, 1)),
            ("Label_1".to_string(), (3, 0)),
        ]);
        let mut others = HashMap::from([(
            "b".to_string(),
            Counts::from([
                ("DRAFT".to_string(), (0, 5)),
                ("Label_9".to_string(), (1, 0)),
            ]),
        )]);
        // The shown account's stale Drafts count corrected; its label's count stays.
        let found = Counts::from([("DRAFT".to_string(), (0, 0))]);
        keep("a", "a", found, &mut counts, &mut others);
        assert_eq!(counts["DRAFT"], (0, 0));
        assert_eq!(counts["Label_1"], (3, 0));
        // Another account's: replaced, the shown one's left alone.
        let found = Counts::from([("DRAFT".to_string(), (0, 2))]);
        keep("a", "b", found, &mut counts, &mut others);
        assert_eq!(others["b"], Counts::from([("DRAFT".to_string(), (0, 2))]));
        assert_eq!(counts.len(), 2);
        // A failed answer changes nothing.
        keep("a", "a", Counts::new(), &mut counts, &mut others);
        keep("a", "b", Counts::new(), &mut counts, &mut others);
        assert_eq!(counts["DRAFT"], (0, 0));
        assert_eq!(others["b"]["DRAFT"], (0, 2));
    }

    #[test]
    fn an_unknown_count_stays_unknown() {
        let mut counts = Counts::new();
        shift(&mut counts, "DRAFT", 0, -1);
        assert!(counts.is_empty());
    }

    #[test]
    fn a_mailbox_listed_whole_is_counted_from_its_rows() {
        let rows = [
            row(true, &["INBOX", "Label_7"]),
            row(true, &["Label_7"]),
            row(false, &["INBOX", "Label_7"]),
        ];
        // Drafts: every row.
        assert_eq!(listed(&rows, true, false), 3);
        // The inbox and its tabs: the unread rows.
        assert_eq!(listed(&rows, false, false), 2);
        // A label: the unread rows still in the inbox.
        assert_eq!(listed(&rows, false, true), 1);
        let mut counts = Counts::from([("DRAFT".to_string(), (0, 2))]);
        assert!(set(&mut counts, "DRAFT", true, 0));
        assert!(!set(&mut counts, "DRAFT", true, 0));
        assert_eq!(counts["DRAFT"], (0, 0));
        assert!(set(&mut counts, "INBOX", false, 4));
        assert_eq!(counts["INBOX"], (4, 0));
    }
}
