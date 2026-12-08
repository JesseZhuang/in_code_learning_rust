pub struct Solution;

impl Solution {
    /// O(n) time and O(n) space, where n is the number of letters.
    pub fn make_good(s: String) -> String {
        let mut stack = Vec::<char>::new();

        for letter in s.chars() {
            // The stack contains the reduced prefix, so only its top can cancel this letter.
            if stack
                .last()
                .is_some_and(|&top| top != letter && top.eq_ignore_ascii_case(&letter))
            {
                stack.pop();
            } else {
                stack.push(letter);
            }
        }

        stack.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn keeps_a_great_string() {
        assert_eq!(Solution::make_good("aBcD".to_string()), "aBcD");
    }

    #[test]
    fn removes_opposite_case_pairs() {
        assert_eq!(Solution::make_good("leEeetcode".to_string()), "leetcode");
        assert_eq!(Solution::make_good("aAa".to_string()), "a");
    }

    #[test]
    fn removes_newly_adjacent_pairs() {
        assert_eq!(Solution::make_good("abBAc".to_string()), "c");
    }

    #[test]
    fn keeps_same_case_pairs() {
        assert_eq!(Solution::make_good("aaBB".to_string()), "aaBB");
    }

    #[test]
    fn keeps_one_letter() {
        assert_eq!(Solution::make_good("s".to_string()), "s");
    }

    #[test]
    fn can_cancel_every_letter() {
        assert_eq!(Solution::make_good("abBAcC".to_string()), "");
    }
}
