//! Counts on a small space.

use super::Space;

#[test]
fn a_count_goes_past_the_bound_and_gives_back_its_bytes_when_it_drops() {
    let space = Space::new(10);
    let mut count = space.count();
    count.add(12);
    let mut other = space.count();
    other.add(3);
    assert_eq!(count.bytes(), 12);
    assert_eq!(space.claimed(), 15);
    drop(count);
    assert_eq!(space.claimed(), 3);
    drop(other);
    assert_eq!(space.claimed(), 0);
}

#[test]
fn a_bound_reloads_live() {
    let space = Space::new(10);
    space.set_max(5);
    assert_eq!(space.max(), 5);
}
