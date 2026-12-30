/// Finds the length of the longest bitonic subsequence of the input array.
///
/// A bitonic subsequence is a subsequence that first strictly increases and then
/// strictly decreases. Either the increasing or the decreasing part may be empty, so
/// a strictly increasing or a strictly decreasing subsequence is also bitonic.
///
/// The algorithm fills two tables:
/// - `increasing[i]` holds the length of the longest strictly increasing subsequence
///   of `input_array[..=i]` that ends at index `i`.
/// - `decreasing[i]` holds the length of the longest strictly decreasing subsequence
///   of `input_array[i..]` that starts at index `i`.
///
/// Every index `i` is then treated as the peak of the bitonic subsequence, giving a
/// total length of `increasing[i] + decreasing[i] - 1` (the peak is counted in both
/// tables). The answer is the maximum of that value over all indices.
///
/// Time complexity: O(n^2). Space complexity: O(n).
///
/// Inspired by [this GeeksforGeeks article](https://www.geeksforgeeks.org/longest-bitonic-subsequence-dp-15/).
pub fn longest_bitonic_subsequence<T: Ord>(input_array: &[T]) -> usize {
    let n = input_array.len();
    if n == 0 {
        return 0;
    }

    let mut increasing = vec![1_usize; n];
    for i in 0..n {
        for j in 0..i {
            if input_array[i] > input_array[j] {
                increasing[i] = increasing[i].max(increasing[j] + 1);
            }
        }
    }

    let mut decreasing = vec![1_usize; n];
    for i in (0..n).rev() {
        for j in (i + 1)..n {
            if input_array[i] > input_array[j] {
                decreasing[i] = decreasing[i].max(decreasing[j] + 1);
            }
        }
    }

    (0..n)
        .map(|i| increasing[i] + decreasing[i] - 1)
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::longest_bitonic_subsequence;

    #[test]
    fn test_empty() {
        assert_eq!(longest_bitonic_subsequence::<i32>(&[]), 0);
    }

    #[test]
    fn test_single_element() {
        assert_eq!(longest_bitonic_subsequence(&[7]), 1);
    }

    #[test]
    fn test_all_equal() {
        assert_eq!(longest_bitonic_subsequence(&[1, 1, 1]), 1);
        assert_eq!(longest_bitonic_subsequence(&[2, 2]), 1);
        assert_eq!(longest_bitonic_subsequence(&[3, 3, 3]), 1);
    }

    #[test]
    fn test_strictly_increasing() {
        assert_eq!(longest_bitonic_subsequence(&[1, 2, 3, 4, 5]), 5);
    }

    #[test]
    fn test_strictly_decreasing() {
        assert_eq!(longest_bitonic_subsequence(&[5, 4, 3, 2, 1]), 5);
    }

    #[test]
    fn test_classic_bitonic() {
        assert_eq!(longest_bitonic_subsequence(&[1, 11, 2, 10, 4, 5, 2, 1]), 6);
    }

    #[test]
    fn test_peak_in_middle() {
        assert_eq!(longest_bitonic_subsequence(&[12, 3, 10, 7, 9, 6, 2, 1]), 6);
    }

    #[test]
    fn test_full_mountain() {
        assert_eq!(
            longest_bitonic_subsequence(&[10, 20, 30, 40, 30, 20, 10]),
            7
        );
    }

    #[test]
    fn test_duplicated_prefix() {
        assert_eq!(longest_bitonic_subsequence(&[2, 2, 2, 3, 1]), 3);
    }

    #[test]
    fn test_two_elements() {
        assert_eq!(longest_bitonic_subsequence(&[1, 2]), 2);
        assert_eq!(longest_bitonic_subsequence(&[1, 0, 2]), 2);
    }

    #[test]
    fn test_mixed_inputs() {
        assert_eq!(longest_bitonic_subsequence(&[1, 10, 2, 30]), 3);
        assert_eq!(longest_bitonic_subsequence(&[5, 8, 3, 7, 9, 1]), 4);
        assert_eq!(
            longest_bitonic_subsequence(&[10, 9, 2, 5, 3, 7, 101, 18]),
            5
        );
        assert_eq!(longest_bitonic_subsequence(&[1, 3, 5, 4, 2, 6]), 5);
        assert_eq!(
            longest_bitonic_subsequence(&[0, 8, 4, 12, 2, 10, 6, 14, 1, 9]),
            6
        );
        assert_eq!(longest_bitonic_subsequence(&[5, 1, 4, 2, 3]), 3);
        assert_eq!(longest_bitonic_subsequence(&[3, 3, 3, 4, 2]), 3);
        assert_eq!(longest_bitonic_subsequence(&[0, 1, 0, 3, 2, 3]), 4);
    }

    #[test]
    fn test_works_with_other_orderable_types() {
        let chars: Vec<char> = vec!['a', 'c', 'b'];
        assert_eq!(longest_bitonic_subsequence(&chars), 3);
        let strings: Vec<&str> = vec!["a", "c", "b"];
        assert_eq!(longest_bitonic_subsequence(&strings), 3);
    }
}
