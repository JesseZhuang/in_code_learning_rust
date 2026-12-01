use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    // O(1) time and space for the fixed nine-digit sequence (at most 45 BFS states).
    pub fn sequential_digits(low: i32, high: i32) -> Vec<i32> {
        let mut queue: VecDeque<i32> = (1..=9).collect();
        let mut result = Vec::new();

        while let Some(number) = queue.pop_front() {
            if (low..=high).contains(&number) {
                result.push(number);
            }

            let last_digit = number % 10;
            if last_digit < 9 {
                queue.push_back(number * 10 + last_digit + 1);
            }
        }

        result.sort_unstable();
        result
    }

    // O(1) time and space for the fixed nine-digit sequence (at most 36 substrings).
    pub fn sequential_digits_by_substring(low: i32, high: i32) -> Vec<i32> {
        let digits = b"123456789";
        let mut result = Vec::new();

        for start in 0..digits.len() {
            let mut number = 0;
            for (offset, &digit) in digits[start..].iter().enumerate() {
                number = number * 10 + (digit - b'0') as i32;
                if offset >= 1 && (low..=high).contains(&number) {
                    result.push(number);
                }
            }
        }

        result.sort_unstable();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn bfs_sample_range_100_to_300() {
        assert_eq!(Solution::sequential_digits(100, 300), vec![123, 234]);
    }

    #[test]
    fn bfs_sample_range_1000_to_13000() {
        assert_eq!(
            Solution::sequential_digits(1000, 13000),
            vec![1234, 2345, 3456, 4567, 5678, 6789, 12345]
        );
    }

    #[test]
    fn bfs_includes_both_range_endpoints() {
        assert_eq!(
            Solution::sequential_digits(234, 678),
            vec![234, 345, 456, 567, 678]
        );
    }

    #[test]
    fn bfs_includes_exact_two_digit_value() {
        assert_eq!(Solution::sequential_digits(12, 12), vec![12]);
    }

    #[test]
    fn bfs_returns_empty_when_no_values_match() {
        assert_eq!(Solution::sequential_digits(10, 11), vec![]);
    }

    #[test]
    fn bfs_includes_largest_sequential_digit_number() {
        assert_eq!(
            Solution::sequential_digits(123456789, 123456789),
            vec![123456789]
        );
    }

    #[test]
    fn substring_sample_range_100_to_300() {
        assert_eq!(
            Solution::sequential_digits_by_substring(100, 300),
            vec![123, 234]
        );
    }

    #[test]
    fn substring_sample_range_1000_to_13000() {
        assert_eq!(
            Solution::sequential_digits_by_substring(1000, 13000),
            vec![1234, 2345, 3456, 4567, 5678, 6789, 12345]
        );
    }

    #[test]
    fn substring_includes_both_range_endpoints() {
        assert_eq!(
            Solution::sequential_digits_by_substring(234, 678),
            vec![234, 345, 456, 567, 678]
        );
    }

    #[test]
    fn substring_includes_exact_two_digit_value() {
        assert_eq!(Solution::sequential_digits_by_substring(12, 12), vec![12]);
    }

    #[test]
    fn substring_returns_empty_when_no_values_match() {
        assert_eq!(Solution::sequential_digits_by_substring(10, 11), vec![]);
    }

    #[test]
    fn substring_includes_largest_sequential_digit_number() {
        assert_eq!(
            Solution::sequential_digits_by_substring(123456789, 123456789),
            vec![123456789]
        );
    }
}
