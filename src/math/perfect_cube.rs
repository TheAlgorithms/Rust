// Check if a number is a perfect cube using binary search.
pub fn perfect_cube_binary_search(n: i64) -> bool {
    // `unsigned_abs` is defined for every i64, including `i64::MIN`.
    let target = n.unsigned_abs();

    // Initialize left and right boundaries for binary search.
    let mut left = 0u64;
    let mut right = target;

    // Binary search loop to find the cube root.
    while left <= right {
        // Calculate the mid-point.
        let mid = left + (right - left) / 2;
        // Calculate the cube of the mid-point. Overflow means the cube is larger
        // than any u64, so it cannot equal `target`.
        let cube = match mid
            .checked_mul(mid)
            .and_then(|square| square.checked_mul(mid))
        {
            Some(cube) => cube,
            None => {
                right = mid - 1;
                continue;
            }
        };

        // Check if the cube equals the original number.
        match cube.cmp(&target) {
            std::cmp::Ordering::Equal => return true,
            std::cmp::Ordering::Less => left = mid + 1,
            std::cmp::Ordering::Greater => right = mid - 1,
        }
    }

    // If no cube root is found, return false.
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! test_perfect_cube {
        ($($name:ident: $inputs:expr,)*) => {
        $(
            #[test]
            fn $name() {
                let (n, expected) = $inputs;
                assert_eq!(perfect_cube_binary_search(n), expected);
                assert_eq!(perfect_cube_binary_search(-n), expected);
            }
        )*
        }
    }

    test_perfect_cube! {
        num_0_a_perfect_cube: (0, true),
        num_1_is_a_perfect_cube: (1, true),
        num_27_is_a_perfect_cube: (27, true),
        num_64_is_a_perfect_cube: (64, true),
        num_8_is_a_perfect_cube: (8, true),
        num_2_is_not_a_perfect_cube: (2, false),
        num_3_is_not_a_perfect_cube: (3, false),
        num_4_is_not_a_perfect_cube: (4, false),
        num_5_is_not_a_perfect_cube: (5, false),
        num_999_is_not_a_perfect_cube: (999, false),
        num_1000_is_a_perfect_cube: (1000, true),
        num_1001_is_not_a_perfect_cube: (1001, false),
        num_2005142581_is_a_perfect_cube: (2005142581, true),
        num_1e12_is_a_perfect_cube: (1_000_000_000_000, true),
        num_i64_max_is_not_a_perfect_cube: (i64::MAX, false),
    }

    // i64::MIN cannot go through the macro above: that macro also evaluates `-n`,
    // and negating i64::MIN overflows. i64::MIN == (-2097152)^3, so it is a cube.
    #[test]
    fn num_i64_min_is_a_perfect_cube() {
        assert!(perfect_cube_binary_search(i64::MIN));
    }
}
