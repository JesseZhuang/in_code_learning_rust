//! LeetCode 63, medium, Unique Paths II.
pub struct Solution;

impl Solution {
    /// 1D rolling DP, time O(m*n), space O(n)
    pub fn unique_paths_with_obstacles(obstacle_grid: Vec<Vec<i32>>) -> i32 {
        let n = obstacle_grid[0].len();
        let mut dp = vec![0i64; n];
        dp[0] = 1;
        for row in &obstacle_grid {
            // outer O(m)
            for j in 0..n {
                // inner O(n), together O(m*n)
                if row[j] == 1 {
                    dp[j] = 0;
                } else if j > 0 {
                    dp[j] += dp[j - 1];
                }
            }
        }
        dp[n - 1] as i32
    }

    /// 2D DP with padding, time O(m*n), space O(m*n)
    pub fn unique_paths_with_obstacles_2d(obstacle_grid: Vec<Vec<i32>>) -> i32 {
        let (m, n) = (obstacle_grid.len(), obstacle_grid[0].len());
        let mut dp = vec![vec![0i64; n + 1]; m + 1];
        dp[0][1] = 1;
        for i in 1..=m {
            for j in 1..=n {
                if obstacle_grid[i - 1][j - 1] == 0 {
                    dp[i][j] = dp[i - 1][j] + dp[i][j - 1];
                }
            }
        }
        dp[m][n] as i32
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    fn check(expected: i32, grid: Vec<Vec<i32>>) {
        assert_eq!(expected, Solution::unique_paths_with_obstacles(grid.clone()));
        assert_eq!(expected, Solution::unique_paths_with_obstacles_2d(grid));
    }

    #[test]
    fn examples() {
        check(2, vec![vec![0, 0, 0], vec![0, 1, 0], vec![0, 0, 0]]);
        check(1, vec![vec![0, 1], vec![0, 0]]);
    }

    #[test]
    fn edge_cases() {
        check(1, vec![vec![0]]);
        check(0, vec![vec![1]]);
        check(0, vec![vec![1, 0], vec![0, 0]]);
        check(0, vec![vec![0, 0], vec![0, 1]]);
        check(0, vec![vec![0, 1, 0]]);
        check(1, vec![vec![0], vec![0], vec![0]]);
        check(0, vec![vec![0, 0], vec![1, 1], vec![0, 0]]);
    }

    #[test]
    fn large() {
        let mut grid = vec![vec![0; 17]; 17];
        check(601080390, grid.clone());
        grid[8][8] = 1;
        check(601080390 - 12870 * 12870, grid);
    }
}
