//! Swiping a row of the message list with two fingers on the trackpad, as on iOS
//! (`SwipeActions.swift`): to the right, one button (Done); to the left, two (Snooze, then
//! Trash at the edge). The row follows the fingers and the buttons grow in beside it; let go
//! under half way and it springs back, past half way it stays open on its buttons, and a
//! full swipe runs the outermost one. Which actions the swipes have is set in Settings ›
//! General and kept next to the settings (`swipes.json`), like the list's look.
//!
//! This file holds what can be decided without a window: the actions, the sizes and the
//! decisions (`Metrics`), and which way a trackpad gesture goes (`Lock`). The list draws
//! and runs them (`swiping.rs`).

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// What a swipe button does: the list's own actions, as its keys run them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SwipeAction {
    /// No button on that side (or in that place).
    #[default]
    None,
    /// E: out of the inbox (back to it from Done, Spam, Trash and Snoozed).
    Done,
    /// H: the Snooze menu, at the row.
    Snooze,
    /// Backspace: to Trash (in Trash, asks before deleting forever).
    Trash,
    /// U: read or unread.
    Read,
    /// S: starred or not.
    Star,
}

impl SwipeAction {
    /// In the order Settings offers them.
    pub const ALL: [SwipeAction; 6] = [
        SwipeAction::None,
        SwipeAction::Done,
        SwipeAction::Snooze,
        SwipeAction::Trash,
        SwipeAction::Read,
        SwipeAction::Star,
    ];

    /// Its name in Settings.
    pub fn name(self) -> gpui::SharedString {
        match self {
            SwipeAction::None => t!("actions-swipe-none"),
            SwipeAction::Done => t!("actions-swipe-done"),
            SwipeAction::Snooze => t!("actions-swipe-snooze"),
            SwipeAction::Trash => t!("actions-swipe-trash"),
            SwipeAction::Read => t!("actions-swipe-read"),
            SwipeAction::Star => t!("actions-swipe-star"),
        }
    }
}

/// The swipes' actions. Right: the one button, run by a full swipe. Left: the button beside
/// the row (`left`) and the one at the edge (`left_full`), which a full swipe runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Swipes {
    pub right: SwipeAction,
    pub left: SwipeAction,
    pub left_full: SwipeAction,
}

/// As on iOS: Done to the right; Snooze then Trash to the left.
impl Default for Swipes {
    fn default() -> Self {
        Self {
            right: SwipeAction::Done,
            left: SwipeAction::Snooze,
            left_full: SwipeAction::Trash,
        }
    }
}

impl Swipes {
    /// The buttons to the right of a row swiped left, from the row out (the outermost
    /// last): no None, and one button where both places have the same action.
    pub fn left_buttons(self) -> Vec<SwipeAction> {
        let mut out = Vec::with_capacity(2);
        for action in [self.left, self.left_full] {
            if action != SwipeAction::None && !out.contains(&action) {
                out.push(action);
            }
        }
        out
    }

    /// The button to the left of a row swiped right.
    pub fn right_buttons(self) -> Vec<SwipeAction> {
        (self.right != SwipeAction::None)
            .then_some(self.right)
            .into_iter()
            .collect()
    }
}

fn path() -> Option<std::path::PathBuf> {
    crate::folders::data_file("swipes.json")
}

/// The saved swipes; iOS's where none are saved (or the file is not understood).
pub fn load() -> Swipes {
    crate::window_frame::kept()
        .then(path)
        .flatten()
        .and_then(|path| std::fs::read(path).ok())
        .map(|bytes| parse(&bytes))
        .unwrap_or_default()
}

fn parse(bytes: &[u8]) -> Swipes {
    serde_json::from_slice(bytes).unwrap_or_default()
}

/// Blocking: call it off the main thread.
pub fn save(swipes: Swipes) {
    let Some(path) = path().filter(|_| crate::window_frame::kept()) else {
        return;
    };
    let partial = path.with_extension("json.partial");
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| serde_json::to_vec(&swipes).map_err(std::io::Error::other))
        .and_then(|json| std::fs::write(&partial, json))
        .and_then(|()| std::fs::rename(&partial, &path));
    if written.is_err() {
        eprintln!("nimbra: could not save the swipe actions");
    }
}

// ------------------------------------------------------------------ sizes and decisions

/// A button at full width, and the space between two (iOS's).
pub const BUTTON_W: f32 = 72.;
pub const BUTTON_GAP: f32 = 6.;
/// From the row's content to the nearest button.
pub const CONTENT_GAP: f32 = 12.;
/// From the row's top and bottom.
pub const V_INSET: f32 = 4.;
/// From the list's edge. The rows already sit inside the list's padding, so none.
pub const EDGE_INSET: f32 = 0.;

/// How far the row moves to show `count` buttons at full width.
pub fn open_distance(count: usize) -> f32 {
    let n = count as f32;
    n * BUTTON_W + (n - 1.).max(0.) * BUTTON_GAP + CONTENT_GAP + EDGE_INSET
}

/// Past this, a full swipe runs the outermost action: about 60% of the row, and always well
/// past the open row.
pub fn full_threshold(width: f32, count: usize) -> f32 {
    (width * 0.6).max(open_distance(count) + 48.)
}

/// The buttons share what is out: at full width 72 and 6 apart; less out, narrower and
/// closer (down to a gap of an eighth of the width).
pub fn button_size(available: f32, count: usize) -> (f32, f32) {
    let n = count.max(1) as f32;
    let width = (available - (n - 1.) * BUTTON_GAP) / n;
    if width >= BUTTON_GAP * 8. {
        return (width, BUTTON_GAP);
    }
    let narrow = available / (n + (n - 1.) / 8.);
    (narrow, narrow / 8.)
}

/// Ever slower the further it goes, never past `dimension`.
pub fn rubber_band(distance: f32, dimension: f32) -> f32 {
    let dimension = dimension.max(1.);
    (1. - 1. / (distance * 0.55 / dimension + 1.)) * dimension
}

/// Follows the fingers up to the buttons (to the row's width where a full swipe runs one),
/// then rubber-bands. `count` is the buttons on the side being swiped to.
pub fn resisted(raw: f32, width: f32, count: usize, can_full_swipe: bool) -> f32 {
    let sign = if raw > 0. { 1. } else { -1. };
    let distance = raw.abs();
    if count == 0 {
        return sign * rubber_band(distance, width);
    }
    let free = if can_full_swipe {
        width
    } else {
        open_distance(count)
    };
    if distance <= free {
        return raw;
    }
    sign * (free + rubber_band(distance - free, width))
}

/// Where a row goes when the fingers lift.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Release {
    Close,
    /// Held open, its buttons showing, at this offset.
    Open(f32),
    /// Past the full swipe's threshold: the outermost action runs.
    Run,
}

/// Let go past the threshold, it runs; else it opens when (with the flick's momentum) it
/// is past half way, and closes otherwise. `velocity` is in points a second.
pub fn release(offset: f32, velocity: f32, count: usize, past_threshold: bool) -> Release {
    if past_threshold {
        return Release::Run;
    }
    let projected = offset + velocity * 0.15;
    let open = open_distance(count);
    if count == 0
        || offset == 0.
        || projected.signum() != offset.signum()
        || projected.abs() < open / 2.
    {
        return Release::Close;
    }
    Release::Open(if offset > 0. { open } else { -open })
}

/// How long a row takes to spring open or shut, and the full swipe's button to take over.
pub const SETTLE: Duration = Duration::from_millis(350);
pub const STRETCH: Duration = Duration::from_millis(280);

/// Where a settling row is, `elapsed` after it was let go from `from` toward `to`: a
/// critically damped spring (the list's, with no bounce), or a short ease under Reduce
/// Motion.
pub fn settled(from: f32, to: f32, elapsed: Duration, reduce_motion: bool) -> f32 {
    let t = elapsed.as_secs_f32();
    if reduce_motion {
        let p = (t / 0.2).min(1.);
        return to + (from - to) * (1. - p).powi(3);
    }
    if elapsed >= SETTLE {
        return to;
    }
    let k = 18. * t;
    to + (from - to) * (-k).exp() * (1. + k)
}

/// A full swipe that takes its row out of the list: the row slides the rest of the way
/// out (`LEAVE_SLIDE`), then the room it leaves closes (`LEAVE_CLOSE`), and only then does
/// the action run, so the rows under it move up smoothly instead of jumping.
pub const LEAVE_SLIDE: Duration = Duration::from_millis(200);
pub const LEAVE_CLOSE: Duration = Duration::from_millis(200);

/// The whole of a row's way out, after which its action runs.
pub fn leave_time() -> Duration {
    LEAVE_SLIDE + LEAVE_CLOSE
}

/// A leaving row, `elapsed` after it was let go at `from` toward `to` (the far edge): where
/// it is drawn, and how much of its room has closed (0 to 1). It slides out easing off, then
/// closes easing in and out.
pub fn leaving(from: f32, to: f32, elapsed: Duration) -> (f32, f32) {
    let slide = (elapsed.as_secs_f32() / LEAVE_SLIDE.as_secs_f32()).min(1.);
    let offset = from + (to - from) * (1. - (1. - slide).powi(3));
    let close =
        (elapsed.saturating_sub(LEAVE_SLIDE).as_secs_f32() / LEAVE_CLOSE.as_secs_f32()).min(1.);
    let closed = if close < 0.5 {
        4. * close.powi(3)
    } else {
        1. - (-2. * close + 2.).powi(3) / 2.
    };
    (offset, closed)
}

// ------------------------------------------------------------------ the gesture

/// Fingers on the trackpad: which way this gesture goes. It decides once the fingers have
/// moved `LOCK_AFTER` points: across (more than 1.5 times as much across as up or down, as
/// iOS's pan) it is a swipe for the row, else a scroll for the list, and it keeps that way
/// until the fingers lift. Until it decides, its events are held back (the list must not
/// move with a swipe's first, slightly diagonal, events); a scroll gets what was held. Every
/// event of a swipe is its own, its small movements up and down too, and so is the
/// momentum after it, so the list never moves with it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Lock {
    /// No gesture: a mouse wheel, or the momentum of a scroll.
    #[default]
    Idle,
    /// Fingers down, not yet moved far enough to tell.
    Deciding {
        x: f32,
        y: f32,
    },
    Across,
    Along,
    /// The fingers lifted off a swipe; its momentum is still coming.
    Coasting(Instant),
}

/// The points a gesture moves before its way is decided.
pub const LOCK_AFTER: f32 = 6.;
/// How long a swipe's momentum is swallowed for, at most (a new gesture ends it sooner).
pub const COAST: Duration = Duration::from_millis(1500);

/// What a trackpad event means for the row under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Not the swipe's: the list scrolls (or pulls to refresh) as before.
    Pass,
    /// Not yet decided: nothing may use it yet.
    Hold,
    /// Just decided to be a scroll, after this much up or down held back: the list takes
    /// it, and an open row closes.
    Scroll(f32),
    /// Just decided to be a swipe, this far across so far.
    Begin(f32),
    /// The swipe moved this much more.
    Track(f32),
    /// The fingers lifted off the swipe.
    End,
    /// The swipe's (or its momentum's): nothing else may use it.
    Swallow,
}

/// The phase of a trackpad event, as GPUI gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Started,
    Moved,
    Ended,
}

impl Lock {
    pub fn step(&mut self, phase: Phase, dx: f32, dy: f32, now: Instant) -> Step {
        match phase {
            Phase::Started => {
                // A new gesture; what came before it is over.
                *self = Lock::Deciding { x: 0., y: 0. };
                self.decide(dx, dy)
            }
            Phase::Moved => match *self {
                Lock::Idle | Lock::Along => Step::Pass,
                Lock::Across => Step::Track(dx),
                Lock::Deciding { .. } => self.decide(dx, dy),
                Lock::Coasting(since) => {
                    if now.duration_since(since) < COAST {
                        Step::Swallow
                    } else {
                        *self = Lock::Idle;
                        Step::Pass
                    }
                }
            },
            Phase::Ended => match *self {
                Lock::Across => {
                    *self = Lock::Coasting(now);
                    Step::End
                }
                Lock::Coasting(_) => Step::Swallow,
                _ => {
                    *self = Lock::Idle;
                    Step::Pass
                }
            },
        }
    }

    /// The swipe is not for a row after all (none under the fingers, or none that swipes
    /// that way): the rest of the gesture scrolls.
    pub fn give_up(&mut self) {
        *self = Lock::Along;
    }

    fn decide(&mut self, dx: f32, dy: f32) -> Step {
        let Lock::Deciding { x, y } = self else {
            return Step::Pass;
        };
        *x += dx;
        *y += dy;
        let (x, y) = (*x, *y);
        if x.abs().max(y.abs()) < LOCK_AFTER {
            return Step::Hold;
        }
        if x.abs() > y.abs() * 1.5 {
            *self = Lock::Across;
            Step::Begin(x)
        } else {
            *self = Lock::Along;
            Step::Scroll(y)
        }
    }

    /// Whether the gesture is a swipe the fingers are still on.
    pub fn across(&self) -> bool {
        *self == Lock::Across
    }
}

/// The fingers' speed across, in points a second, smoothed over the last events (the event
/// as they lift carries no movement of its own).
#[derive(Clone, Copy, Debug, Default)]
pub struct Speed {
    last: Option<Instant>,
    per_second: f32,
}

impl Speed {
    pub fn add(&mut self, dx: f32, now: Instant) {
        if let Some(last) = self.last {
            let dt = now.duration_since(last).as_secs_f32().max(1. / 240.);
            // A pause (fingers held still) forgets the flick before it.
            self.per_second = if dt > 0.1 {
                0.
            } else {
                self.per_second * 0.4 + dx / dt * 0.6
            };
        }
        self.last = Some(now);
    }

    pub fn get(&self) -> f32 {
        self.per_second
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_are_ios_done_right_snooze_and_trash_left() {
        let swipes = Swipes::default();
        assert_eq!(swipes.right_buttons(), [SwipeAction::Done]);
        assert_eq!(
            swipes.left_buttons(),
            [SwipeAction::Snooze, SwipeAction::Trash]
        );
    }

    #[test]
    fn swipes_round_trip_and_a_missing_or_odd_file_reads_as_the_defaults() {
        let chosen = Swipes {
            right: SwipeAction::Read,
            left: SwipeAction::None,
            left_full: SwipeAction::Star,
        };
        let json = serde_json::to_vec(&chosen).unwrap();
        assert_eq!(parse(&json), chosen);
        assert_eq!(
            String::from_utf8(json).unwrap(),
            r#"{"right":"read","left":"none","left_full":"star"}"#
        );
        assert_eq!(parse(b"{}"), Swipes::default());
        assert_eq!(parse(b"not json"), Swipes::default());
        // One unknown action (from a newer version): the file is not understood.
        assert_eq!(parse(br#"{"right":"archive"}"#), Swipes::default());
        // Some saved, the rest the defaults.
        let some = parse(br#"{"right":"star"}"#);
        assert_eq!(some.right, SwipeAction::Star);
        assert_eq!(some.left_full, SwipeAction::Trash);
    }

    #[test]
    fn none_leaves_its_place_out_and_one_action_twice_is_one_button() {
        let swipes = Swipes {
            right: SwipeAction::None,
            left: SwipeAction::None,
            left_full: SwipeAction::Trash,
        };
        assert!(swipes.right_buttons().is_empty());
        assert_eq!(swipes.left_buttons(), [SwipeAction::Trash]);
        let twice = Swipes {
            left: SwipeAction::Trash,
            ..swipes
        };
        assert_eq!(twice.left_buttons(), [SwipeAction::Trash]);
    }

    #[test]
    fn the_sizes_are_ios() {
        assert_eq!(open_distance(1), 72. + 12.);
        assert_eq!(open_distance(2), 72. * 2. + 6. + 12.);
        // 60% of a wide row; well past the open row on a narrow one.
        assert_eq!(full_threshold(600., 2), 360.);
        assert_eq!(full_threshold(300., 2), open_distance(2) + 48.);
        assert_eq!(button_size(150., 2), (72., 6.));
        let (w, gap) = button_size(30., 2);
        assert!((w * 2. + gap - 30.).abs() < 0.01 && gap == w / 8.);
    }

    #[test]
    fn the_row_follows_the_fingers_then_resists() {
        // Up to the buttons it follows; past them (no full swipe) it slows down.
        assert_eq!(resisted(-100., 400., 2, false), -100.);
        let far = resisted(-300., 400., 2, false);
        assert!(far < -open_distance(2) && far > -300.);
        // With a full swipe it follows to the row's width.
        assert_eq!(resisted(300., 400., 1, true), 300.);
        // No buttons that way: only a little give.
        let none = resisted(100., 400., 0, true);
        assert!(none > 0. && none < 100.);
    }

    #[test]
    fn letting_go_runs_opens_or_closes() {
        assert_eq!(release(-300., 0., 2, true), Release::Run);
        let open = open_distance(2);
        assert_eq!(release(-open * 0.6, 0., 2, false), Release::Open(-open));
        assert_eq!(release(-open * 0.3, 0., 2, false), Release::Close);
        // A flick carries a short swipe open, and one back closes a long one.
        assert_eq!(release(-open * 0.3, -800., 2, false), Release::Open(-open));
        assert_eq!(release(-open * 0.6, 1200., 2, false), Release::Close);
        assert_eq!(release(50., 0., 0, false), Release::Close);
    }

    #[test]
    fn a_settling_row_ends_where_it_was_going() {
        assert_eq!(settled(80., 0., Duration::ZERO, false), 80.);
        assert_eq!(settled(80., 0., SETTLE, false), 0.);
        let half = settled(80., 0., SETTLE / 4, false);
        assert!(half > 0. && half < 80.);
        assert_eq!(settled(80., 0., Duration::from_millis(200), true), 0.);
    }

    #[test]
    fn a_leaving_row_slides_out_then_its_room_closes() {
        let (offset, closed) = leaving(-200., -400., Duration::ZERO);
        assert_eq!((offset, closed), (-200., 0.));
        // Sliding: on its way out, its room still open.
        let (offset, closed) = leaving(-200., -400., LEAVE_SLIDE / 2);
        assert!(offset < -300. && offset > -400., "{offset}");
        assert_eq!(closed, 0.);
        // Out, then closing.
        assert_eq!(leaving(-200., -400., LEAVE_SLIDE), (-400., 0.));
        let (_, closed) = leaving(-200., -400., LEAVE_SLIDE + LEAVE_CLOSE / 2);
        assert!((closed - 0.5).abs() < 1e-4, "{closed}");
        assert_eq!(leaving(-200., -400., leave_time()), (-400., 1.));
        assert_eq!(leaving(-200., -400., leave_time() * 2), (-400., 1.));
    }

    #[test]
    fn a_gesture_across_is_a_swipe_and_one_along_is_a_scroll() {
        let now = Instant::now();
        let mut lock = Lock::default();
        assert_eq!(lock.step(Phase::Started, 0., 0., now), Step::Hold);
        assert_eq!(lock.step(Phase::Moved, -3., 0.5, now), Step::Hold);
        assert_eq!(lock.step(Phase::Moved, -4., 0.5, now), Step::Begin(-7.));
        assert_eq!(lock.step(Phase::Moved, -10., 4., now), Step::Track(-10.));
        // Once across, it stays across, whatever the fingers do after.
        assert_eq!(lock.step(Phase::Moved, 0., 30., now), Step::Track(0.));
        assert_eq!(lock.step(Phase::Ended, 0., 0., now), Step::End);

        let mut lock = Lock::default();
        lock.step(Phase::Started, 0., 0., now);
        // What was held back goes to the list.
        assert_eq!(lock.step(Phase::Moved, 2., 8., now), Step::Scroll(8.));
        // Once along, across never takes over.
        assert_eq!(lock.step(Phase::Moved, 40., 0., now), Step::Pass);
        assert_eq!(lock.step(Phase::Ended, 0., 0., now), Step::Pass);
        assert_eq!(lock, Lock::Idle);
    }

    #[test]
    fn diagonal_is_a_scroll_unless_clearly_across() {
        let now = Instant::now();
        let mut lock = Lock::default();
        lock.step(Phase::Started, 0., 0., now);
        // Across, but not 1.5 times as much as along.
        assert_eq!(lock.step(Phase::Moved, 7., 5., now), Step::Scroll(5.));
        let mut lock = Lock::default();
        lock.step(Phase::Started, 0., 0., now);
        assert_eq!(lock.step(Phase::Moved, 8., 5., now), Step::Begin(8.));
    }

    #[test]
    fn momentum_never_swipes_and_a_swipes_own_is_swallowed() {
        let now = Instant::now();
        // A mouse wheel, or a scroll's momentum: no Started, so never a swipe.
        let mut lock = Lock::default();
        assert_eq!(lock.step(Phase::Moved, -80., 0., now), Step::Pass);
        assert_eq!(lock, Lock::Idle);

        // After a swipe the momentum is swallowed, for a while at most.
        let mut lock = Lock::default();
        lock.step(Phase::Started, -10., 0., now);
        assert_eq!(lock.step(Phase::Ended, 0., 0., now), Step::End);
        assert_eq!(lock.step(Phase::Moved, -40., 0., now), Step::Swallow);
        assert_eq!(lock.step(Phase::Moved, -1., 0., now + COAST), Step::Pass);
        assert_eq!(lock, Lock::Idle);

        // A new gesture ends the coasting at once.
        let mut lock = Lock::default();
        lock.step(Phase::Started, -10., 0., now);
        lock.step(Phase::Ended, 0., 0., now);
        assert_eq!(lock.step(Phase::Started, 0., 0., now), Step::Hold);
        assert_eq!(lock.step(Phase::Moved, 0., 9., now), Step::Scroll(9.));
    }

    #[test]
    fn a_swipe_keeps_every_event_its_jitter_up_and_down_and_its_end() {
        let now = Instant::now();
        let mut lock = Lock::default();
        // Fingers down, a slightly diagonal start: held, not scrolled.
        assert_eq!(lock.step(Phase::Started, -1., 1., now), Step::Hold);
        assert_eq!(lock.step(Phase::Moved, -3., -1., now), Step::Hold);
        assert_eq!(lock.step(Phase::Moved, -4., 1., now), Step::Begin(-8.));
        // A real trackpad's small movements up and down while across: still the swipe's.
        for dy in [2., -3., 4., -1.5, 0.5] {
            assert!(matches!(
                lock.step(Phase::Moved, -2., dy, now),
                Step::Track(_)
            ));
        }
        // Even a long run straight down does not hand it to the list.
        assert_eq!(lock.step(Phase::Moved, 0., 25., now), Step::Track(0.));
        assert_eq!(lock.step(Phase::Ended, 0., 0., now), Step::End);
        // Its momentum, up, down or across, is swallowed.
        for (dx, dy) in [(-20., 3.), (-10., -2.), (-4., 1.)] {
            assert_eq!(lock.step(Phase::Moved, dx, dy, now), Step::Swallow);
        }
        // Lifted before deciding: nothing, and the next gesture starts afresh.
        let mut lock = Lock::default();
        assert_eq!(lock.step(Phase::Started, 1., 0., now), Step::Hold);
        assert_eq!(lock.step(Phase::Ended, 0., 0., now), Step::Pass);
        assert_eq!(lock, Lock::Idle);
    }

    #[test]
    fn giving_up_hands_the_rest_to_the_list() {
        let now = Instant::now();
        let mut lock = Lock::default();
        lock.step(Phase::Started, 0., 0., now);
        assert_eq!(lock.step(Phase::Moved, 10., 0., now), Step::Begin(10.));
        lock.give_up();
        assert_eq!(lock.step(Phase::Moved, 10., 0., now), Step::Pass);
        assert_eq!(lock.step(Phase::Ended, 0., 0., now), Step::Pass);
    }

    #[test]
    fn the_speed_is_the_recent_flick() {
        let now = Instant::now();
        let mut speed = Speed::default();
        speed.add(-10., now);
        speed.add(-10., now + Duration::from_millis(10));
        assert!(speed.get() < -500.);
        // Held still, then lifted: no flick.
        speed.add(0., now + Duration::from_millis(400));
        assert!(speed.get().abs() < 1.);
    }
}
