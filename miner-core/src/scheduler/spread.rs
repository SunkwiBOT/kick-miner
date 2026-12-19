// ! The channel indices of `0..n`, ordered so that each one picked is as far
// as possible from the ones already picked: the first channel, the last,
// their middle, then the two remaining quarters, and so on by always
// bisecting the widest still-open gap (the earliest gap on a tie).
fn spread_sequence(n: usize) -> Vec<usize> {
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![0];
    }

    let mut sequence = vec![0, n - 1];
    let mut gaps: Vec<(usize, usize)> = vec![(0, n - 1)];

    loop {
        let widest = gaps
            .iter()
            .enumerate()
            .filter(|(_, &(a, b))| b - a > 1)
            .max_by_key(|(_, &(a, b))| (b - a, usize::MAX - a));

        let Some((index, _)) = widest else {
            break;
        };

        let (a, b) = gaps.swap_remove(index);
        let middle = a + (b - a) / 2;

        sequence.push(middle);
        gaps.push((a, middle));
        gaps.push((middle, b));
    }

    sequence
}

pub fn spread_start_index(rank: usize, n: usize) -> usize {
    if n == 0 {
        return 0;
    }

    spread_sequence(n)[rank % n]
}
