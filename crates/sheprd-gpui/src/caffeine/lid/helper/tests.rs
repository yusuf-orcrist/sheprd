use super::*;

/// Runs `hold` for `ticks` waits that are still held; what it set, in order,
/// and what it returned. `succeeds` answers each change.
fn held_for(ticks: usize, succeeds: impl Fn(bool) -> bool) -> (Vec<bool>, bool) {
    let mut set = Vec::new();
    let mut left = ticks;
    let released = hold(
        |stop| {
            set.push(stop);
            succeeds(stop)
        },
        || {
            let held = left > 0;
            left = left.saturating_sub(1);
            held
        },
    );
    (set, released)
}

#[test]
fn each_tick_stops_lid_sleep_again_and_the_end_allows_it_once() {
    assert_eq!(held_for(3, |_| true), (vec![true, true, true, false], true));
}

#[test]
fn a_repeat_that_fails_does_not_end_the_hold() {
    assert_eq!(
        held_for(3, |stop| !stop),
        (vec![true, true, true, false], true)
    );
}

#[test]
fn a_hold_that_ends_at_once_only_allows_lid_sleep() {
    assert_eq!(held_for(0, |_| true), (vec![false], true));
}

#[test]
fn a_release_that_fails_is_reported() {
    assert_eq!(held_for(1, |stop| stop), (vec![true, false], false));
}
