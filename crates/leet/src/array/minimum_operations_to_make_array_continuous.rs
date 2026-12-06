/// LeetCode 2009. Minimum Number of Operations to Make Array Continuous.
pub struct Solution;

impl Solution {
    // Sorting costs O(n log n), followed by an O(n) scan; extra space is O(n).
    pub fn min_operations(mut nums: Vec<i32>) -> i32 {
        let n = nums.len();
        nums.sort_unstable();
        nums.dedup();

        let mut right = 0;
        let mut max_kept = 0;
        for (left, &start) in nums.iter().enumerate() {
            let end = i64::from(start) + n as i64 - 1;
            while right < nums.len() && i64::from(nums[right]) <= end {
                right += 1;
            }
            max_kept = max_kept.max(right - left);
        }

        (n - max_kept) as i32
    }

    // Sorting and n binary searches take O(n log n) time; extra space is O(n).
    pub fn min_operations_binary_search(mut nums: Vec<i32>) -> i32 {
        let n = nums.len();
        nums.sort_unstable();
        nums.dedup();

        let mut max_kept = 0;
        for (left, &start) in nums.iter().enumerate() {
            let end = i64::from(start) + n as i64 - 1;
            let kept = nums[left..].partition_point(|&num| i64::from(num) <= end);
            max_kept = max_kept.max(kept);
        }

        (n - max_kept) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    fn assert_both(nums: &[i32], expected: i32) {
        assert_eq!(
            Solution::min_operations(nums.to_vec()),
            expected,
            "{nums:?}"
        );
        assert_eq!(
            Solution::min_operations_binary_search(nums.to_vec()),
            expected,
            "{nums:?}"
        );
    }

    #[test]
    fn already_continuous() {
        assert_both(&[4, 2, 5, 3], 0);
    }

    #[test]
    fn one_replacement() {
        assert_both(&[1, 2, 3, 5, 6], 1);
    }

    #[test]
    fn large_gaps() {
        assert_both(&[1, 10, 100, 1000], 3);
    }

    #[test]
    fn duplicates() {
        assert_both(&[1, 2, 2, 3, 7], 2);
    }

    #[test]
    fn all_duplicates() {
        assert_both(&[7, 7, 7, 7], 3);
    }

    #[test]
    fn one_element() {
        assert_both(&[42], 0);
    }

    #[test]
    fn values_near_one_billion() {
        assert_both(&[1_000_000_000, 1, 999_999_997, 999_999_998], 1);
    }
}
