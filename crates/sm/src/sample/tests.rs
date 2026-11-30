//! Tests for the history and the ratio.

use super::*;

#[test]
fn ring_drops_the_oldest_reading_when_full() {
    let mut ring = Ring::default();
    for i in 0..HISTORY_SIZE + 5 {
        ring.push(i as f32);
    }
    let values = ring.values();
    assert_eq!(values.len(), HISTORY_SIZE);
    assert_eq!(values[0], 5.0);
}

#[test]
fn the_peak_of_the_last_readings_ignores_older_ones_and_keeps_the_floor() {
    let mut ring = Ring::default();
    for v in [900.0, 5.0, 50.0, 20.0] {
        ring.push(v);
    }
    assert_eq!(ring.peak_of_last(3, 0.0), 50.0, "the 900 is out of sight");
    assert_eq!(ring.peak_of_last(4, 0.0), 900.0);
    assert_eq!(ring.peak_of_last(3, 100.0), 100.0);
}

#[test]
fn readings_scale_to_a_peak_shared_with_another_ring() {
    let mut ring = Ring::default();
    ring.push(50.0);
    ring.push(100.0);
    assert_eq!(ring.scaled_to(1000.0), [0.05, 0.1]);
    assert_eq!(ring.scaled_to(100.0), [0.5, 1.0]);
}

#[test]
fn ratio_is_zero_without_a_total() {
    assert_eq!(ratio(5, 0), 0.0);
    assert_eq!(ratio(1, 4), 0.25);
}

#[test]
fn the_machine_can_be_read() {
    let Ok(sampler) = Sampler::new() else { return }; // a sandbox may hide the machine
    assert!(sampler.snapshot.memory_total > 0);
    assert!(!sampler.snapshot.procs.is_empty());
}

#[test]
fn every_core_keeps_its_own_history() {
    let Ok(mut sampler) = Sampler::new() else { return }; // a sandbox may hide the machine
    sampler.refresh();
    assert_eq!(sampler.core_history.len(), sampler.snapshot.cores.len());
    assert!(sampler.core_history.iter().all(|ring| ring.values().len() == 2));
}
