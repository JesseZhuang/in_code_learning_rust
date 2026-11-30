//! LeetCode 328, medium, tags: linked list, two pointers.

use crate::list::list_node::ListNode;

pub struct Solution;

impl Solution {
    /// Group nodes by 1-based position, preserving order within each group.
    /// O(n) time and O(1) extra space.
    pub fn odd_even_list(mut head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut odd_head = None;
        let mut even_head = None;
        let mut odd_tail = &mut odd_head;
        let mut even_tail = &mut even_head;

        // Detach each node and append it to the tail of its group.
        while let Some(mut odd_node) = head {
            head = odd_node.next.take();
            odd_tail = &mut odd_tail.insert(odd_node).next;

            let Some(mut even_node) = head else {
                break;
            };
            head = even_node.next.take();
            even_tail = &mut even_tail.insert(even_node).next;
        }

        *odd_tail = even_head;
        odd_head
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;
    use crate::list::list_node::{from_vec, to_vec};

    fn assert_reordered(input: &[i32], expected: &[i32]) {
        let head = from_vec(input);
        assert_eq!(to_vec(Solution::odd_even_list(head)), expected);
    }

    #[test]
    fn first_example() {
        assert_reordered(&[1, 2, 3, 4, 5], &[1, 3, 5, 2, 4]);
    }

    #[test]
    fn second_example() {
        assert_reordered(&[2, 1, 3, 5, 6, 4, 7], &[2, 3, 6, 7, 1, 5, 4]);
    }

    #[test]
    fn empty_list() {
        assert_reordered(&[], &[]);
    }

    #[test]
    fn single_node() {
        assert_reordered(&[-1], &[-1]);
    }

    #[test]
    fn two_nodes() {
        assert_reordered(&[2, 1], &[2, 1]);
    }

    #[test]
    fn even_length_with_duplicates_and_negatives() {
        assert_reordered(&[8, -1, -1, 8, -3, 2], &[8, -1, -3, -1, 8, 2]);
    }
}
