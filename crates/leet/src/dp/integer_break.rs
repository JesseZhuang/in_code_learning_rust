/// LeetCode 343: Integer Break.
pub struct Solution;

impl Solution {
    /// Greedily split into 3s, leaving a remainder of 2, 3, or 4.
    /// O(n) time, O(1) space.
    pub fn integer_break_greedy(mut n: i32) -> i32 {
        if n <= 3 {
            return n - 1;
        }

        let mut product = 1;
        while n > 4 {
            product *= 3;
            n -= 3;
        }
        product * n
    }

    /// Try every first part and use the best product for the remaining length.
    /// O(n^2) time, O(n) space.
    pub fn integer_break_dp(n: i32) -> i32 {
        let n = n as usize;
        let mut best = vec![0; n + 1];
        best[1] = 1;

        for total in 2..=n {
            for first in 1..total {
                let remaining = total - first;
                let best_remainder = (remaining as i32).max(best[remaining]);
                best[total] = best[total].max(first as i32 * best_remainder);
            }
        }
        best[n]
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    fn check(n: i32, expected: i32) {
        assert_eq!(Solution::integer_break_greedy(n), expected, "greedy n={n}");
        assert_eq!(Solution::integer_break_dp(n), expected, "DP n={n}");
    }

    #[test]
    fn integer_break_known_cases() {
        for (n, expected) in [
            (2, 1),
            (3, 2),
            (4, 4),
            (5, 6),
            (7, 12),
            (8, 18),
            (10, 36),
            (58, 1_549_681_956),
        ] {
            check(n, expected);
        }
    }
}
