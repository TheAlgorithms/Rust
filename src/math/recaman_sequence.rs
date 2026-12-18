use std::collections::HashSet;

/// Returns the first `n` terms of Recaman's sequence.
///
/// Recaman's sequence is defined by `a(0) = 0` and, for `n > 0`,
/// `a(n) = a(n - 1) - n` if the result is positive and has not
/// appeared before; otherwise `a(n) = a(n - 1) + n`.
///
/// # Arguments
///
/// * `n` - The number of terms to generate.
pub fn recaman_sequence(n: usize) -> Vec<i64> {
    let mut sequence: Vec<i64> = Vec::with_capacity(n);
    let mut seen: HashSet<i64> = HashSet::new();

    for i in 0..n {
        let next = if i == 0 {
            0
        } else {
            let previous = sequence[i - 1];
            let candidate = previous - i as i64;
            if candidate > 0 && !seen.contains(&candidate) {
                candidate
            } else {
                previous + i as i64
            }
        };
        sequence.push(next);
        seen.insert(next);
    }

    sequence
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        assert_eq!(recaman_sequence(0), Vec::<i64>::new());
    }

    #[test]
    fn test_first_term() {
        assert_eq!(recaman_sequence(1), vec![0]);
    }

    #[test]
    fn test_first_twenty_terms() {
        assert_eq!(
            recaman_sequence(20),
            vec![0, 1, 3, 6, 2, 7, 13, 20, 12, 21, 11, 22, 10, 23, 9, 24, 8, 25, 43, 62]
        );
    }
}
