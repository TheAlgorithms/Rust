//! This module provides an implementation of a binary search algorithm that
//! finds the lower and upper bounds of an element in an array sorted in ascending order.
//! In Python, better known as `bisect_left` and `bisect_right`;
//! in C++, `std::lower_bound` and `std::upper_bound`;
//! in Rust, `slice::partition_point`.

/// Returns the index of the first element in `arr` which is not less than `item`.
/// If all elements are less than `item`, returns `arr.len()`.
///
/// # Examples
///
/// ```
/// use the_algorithms_rust::searching::lower_bound;
/// let arr = [1, 3, 3, 5, 7];
/// assert_eq!(lower_bound(&3, &arr), 1);
/// assert_eq!(lower_bound(&4, &arr), 3);
/// assert_eq!(lower_bound(&8, &arr), 5);
/// ```
pub fn lower_bound<T: Ord>(item: &T, arr: &[T]) -> usize {
    let (mut left, mut right) = (0, arr.len());
    while left < right {
        let mid = left + (right - left) / 2;
        if arr[mid] < *item {
            left = mid + 1;
        } else {
            right = mid;
        }
    }
    left
}

/// Returns the index of the first element in `arr` which is greater than `item`.
/// If no elements are greater than `item`, returns `arr.len()`.
///
/// # Examples
///
/// ```
/// use the_algorithms_rust::searching::upper_bound;
/// let arr = [1, 3, 3, 5, 7];
/// assert_eq!(upper_bound(&3, &arr), 3);
/// assert_eq!(upper_bound(&4, &arr), 3);
/// assert_eq!(upper_bound(&8, &arr), 5);
/// ```
pub fn upper_bound<T: Ord>(item: &T, arr: &[T]) -> usize {
    let (mut left, mut right) = (0, arr.len());
    while left < right {
        let mid = left + (right - left) / 2;
        if arr[mid] <= *item {
            left = mid + 1;
        } else {
            right = mid;
        }
    }
    left
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lower_bound() {
        let arr = [1, 3, 3, 5, 7];
        assert_eq!(lower_bound(&3, &arr), 1);
        assert_eq!(lower_bound(&4, &arr), 3);
        assert_eq!(lower_bound(&8, &arr), 5);
    }

    #[test]
    fn test_upper_bound() {
        let arr = [1, 3, 3, 5, 7];
        assert_eq!(upper_bound(&3, &arr), 3);
        assert_eq!(upper_bound(&4, &arr), 3);
        assert_eq!(upper_bound(&8, &arr), 5);
    }

    #[test]
    fn test_empty_array() {
        let arr: [i32; 0] = [];
        assert_eq!(lower_bound(&3, &arr), 0);
        assert_eq!(upper_bound(&3, &arr), 0);
    }

    #[test]
    fn test_single_element_array() {
        let arr = [5];
        assert_eq!(lower_bound(&3, &arr), 0);
        assert_eq!(upper_bound(&3, &arr), 0);
        assert_eq!(lower_bound(&5, &arr), 0);
        assert_eq!(upper_bound(&5, &arr), 1);
        assert_eq!(lower_bound(&7, &arr), 1);
        assert_eq!(upper_bound(&7, &arr), 1);
    }

    #[test]
    fn test_item_below_first_element() {
        let arr = [1, 3, 3, 5, 7];
        assert_eq!(lower_bound(&0, &arr), 0);
        assert_eq!(upper_bound(&0, &arr), 0);
    }

    #[test]
    fn test_all_elements_equal() {
        let arr = [3, 3, 3, 3, 3];
        assert_eq!(lower_bound(&3, &arr), 0);
        assert_eq!(upper_bound(&3, &arr), 5);
        assert_eq!(lower_bound(&2, &arr), 0);
        assert_eq!(upper_bound(&2, &arr), 0);
        assert_eq!(lower_bound(&4, &arr), 5);
        assert_eq!(upper_bound(&4, &arr), 5);
    }

    #[test]
    fn matches_partition_point() {
        let arr = [1, 2, 2, 4, 4, 4, 7];
        for item in 0..=8 {
            assert_eq!(lower_bound(&item, &arr), arr.partition_point(|x| *x < item));
            assert_eq!(
                upper_bound(&item, &arr),
                arr.partition_point(|x| *x <= item)
            );
        }
    }
}
