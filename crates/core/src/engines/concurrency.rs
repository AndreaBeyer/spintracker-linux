use std::collections::BTreeSet;

pub(crate) const SIX_OR_MORE: usize = 6;

/// Return the peak bucket for each interval, leaving unknown durations at zero.
pub(crate) fn table_buckets<T: Ord + Copy>(intervals: &[(T, T)]) -> Vec<usize> {
    let mut events = Vec::with_capacity(intervals.len() * 2);
    for (id, &(start, end)) in intervals.iter().enumerate() {
        if start < end {
            events.push((start, true, id));
            events.push((end, false, id));
        }
    }
    // Ends precede starts at the same instant, so adjacent Spins do not overlap.
    events.sort_unstable();
    let mut peaks = vec![0; intervals.len()];
    let mut active = 0;
    let mut pending = BTreeSet::new();
    for (_, starting, id) in events {
        if starting {
            active += 1;
            pending.insert(id);
            for &table in &pending {
                peaks[table] = peaks[table].max(active.min(SIX_OR_MORE));
            }
            // Saturated tables still contribute to the count but need no further updates.
            if active >= SIX_OR_MORE {
                pending.clear();
            }
        } else {
            active -= 1;
            pending.remove(&id);
        }
    }
    peaks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peaks_count_only_simultaneous_tables_including_the_spin_itself() {
        assert_eq!(table_buckets(&[(0, 10), (1, 4), (4, 8), (10, 11), (3, 3)]), [2, 2, 2, 1, 0]);
        assert_eq!(table_buckets(&[(0, 1); 7]), [6; 7]);
    }
}
