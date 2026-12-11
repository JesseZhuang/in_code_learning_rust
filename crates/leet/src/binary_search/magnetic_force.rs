/// LeetCode 1552 - Magnetic Force Between Two Balls
pub struct Solution;

impl Solution {
    /// Returns the largest minimum distance between any two of the `m` balls.
    /// Sorting and binary search take O(n log n + n log D) time, where D is
    /// the maximum feasible distance; sorting is in place.
    pub fn max_distance(mut position: Vec<i32>, m: i32) -> i32 {
        position.sort_unstable();

        let span = position[position.len() - 1] - position[0];
        let mut lo = 1;
        // The m - 1 gaps between consecutive balls fit within the span.
        let mut hi = span / (m - 1);

        while lo < hi {
            let mid = lo + (hi - lo + 1) / 2;
            if Self::can_place_balls(&position, m, mid) {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }

        lo
    }

    /// Greedily tests a distance in O(n) time and O(1) extra space.
    fn can_place_balls(position: &[i32], m: i32, min_gap: i32) -> bool {
        let mut placed = 1;
        let mut last = position[0];

        for &basket in &position[1..] {
            if basket - last >= min_gap {
                placed += 1;
                if placed == m {
                    return true;
                }
                last = basket;
            }
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn sample() {
        assert_eq!(Solution::max_distance(vec![1, 2, 3, 4, 7], 3), 3);
    }

    #[test]
    fn unsorted_baskets() {
        assert_eq!(Solution::max_distance(vec![8, 1, 4, 2, 9], 3), 3);
    }

    #[test]
    fn two_balls_use_the_endpoints() {
        assert_eq!(Solution::max_distance(vec![5, 4, 3, 2, 1, 17], 2), 16);
    }

    #[test]
    fn filling_every_basket_uses_the_smallest_adjacent_gap() {
        assert_eq!(Solution::max_distance(vec![10, 3, 15, 1], 4), 2);
    }

    #[test]
    fn large_coordinates() {
        assert_eq!(
            Solution::max_distance(vec![5, 4, 3, 2, 1, 1_000_000_000], 2),
            999_999_999
        );
    }

    #[test]
    fn feasibility_accepts_exact_gaps_and_skips_baskets_that_are_too_close() {
        let position = [1, 2, 5, 6, 9, 10];
        assert!(Solution::can_place_balls(&position, 3, 4));
        assert!(!Solution::can_place_balls(&position, 3, 5));
    }
}
