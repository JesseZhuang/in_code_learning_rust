use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    /// Binary search the latest day and flood-fill to check reachability.
    /// Building the flood calendar and each BFS take O(row * col), and the
    /// binary search makes the total O(row * col * log(row * col)) time.
    /// The flood calendar, visited grid, and queue use O(row * col) space.
    pub fn latest_day_to_cross_bfs(row: i32, col: i32, cells: Vec<Vec<i32>>) -> i32 {
        if row <= 0 || col <= 0 || cells.is_empty() {
            return 0;
        }

        let rows = row as usize;
        let cols = col as usize;
        let mut flooded_on = vec![vec![0; cols]; rows];
        for (day, cell) in cells.iter().enumerate() {
            flooded_on[(cell[0] - 1) as usize][(cell[1] - 1) as usize] = (day + 1) as i32;
        }

        let mut low = 0;
        let mut high = cells.len() as i32;
        let mut latest = 0;
        while low <= high {
            let day = low + (high - low) / 2;
            if Self::can_cross(day, &flooded_on, rows, cols) {
                latest = day;
                low = day + 1;
            } else {
                high = day - 1;
            }
        }
        latest
    }

    /// Reverse the flooding order and join adjacent land cells as they open.
    /// Each cell is activated once and each of its four edges is processed
    /// once, for O(row * col * alpha(row * col)) time and O(row * col) space.
    pub fn latest_day_to_cross_union_find(row: i32, col: i32, cells: Vec<Vec<i32>>) -> i32 {
        if row <= 0 || col <= 0 || cells.is_empty() {
            return 0;
        }

        let rows = row as usize;
        let cols = col as usize;
        let cell_count = rows * cols;
        let top = cell_count;
        let bottom = cell_count + 1;
        let mut parent: Vec<usize> = (0..cell_count + 2).collect();
        let mut size = vec![1; cell_count + 2];
        let mut land = vec![false; cell_count];
        let directions = [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)];

        for day_index in (0..cells.len()).rev() {
            let r = (cells[day_index][0] - 1) as usize;
            let c = (cells[day_index][1] - 1) as usize;
            let id = r * cols + c;
            land[id] = true;

            if r == 0 {
                Self::union(&mut parent, &mut size, id, top);
            }
            if r + 1 == rows {
                Self::union(&mut parent, &mut size, id, bottom);
            }

            for (dr, dc) in directions {
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                if nr < 0 || nr >= rows as isize || nc < 0 || nc >= cols as isize {
                    continue;
                }
                let neighbor = nr as usize * cols + nc as usize;
                if land[neighbor] {
                    Self::union(&mut parent, &mut size, id, neighbor);
                }
            }

            if Self::find(&mut parent, top) == Self::find(&mut parent, bottom) {
                // Opening cells[day_index] restores the grid after day_index floods.
                return day_index as i32;
            }
        }
        0
    }

    fn can_cross(day: i32, flooded_on: &[Vec<i32>], rows: usize, cols: usize) -> bool {
        let mut visited = vec![vec![false; cols]; rows];
        let mut queue = VecDeque::new();
        for c in 0..cols {
            if flooded_on[0][c] > day {
                visited[0][c] = true;
                queue.push_back((0usize, c));
            }
        }

        let directions = [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)];
        while let Some((r, c)) = queue.pop_front() {
            if r + 1 == rows {
                return true;
            }
            for (dr, dc) in directions {
                let nr = r as isize + dr;
                let nc = c as isize + dc;
                if nr < 0 || nr >= rows as isize || nc < 0 || nc >= cols as isize {
                    continue;
                }
                let (nr, nc) = (nr as usize, nc as usize);
                if !visited[nr][nc] && flooded_on[nr][nc] > day {
                    visited[nr][nc] = true;
                    queue.push_back((nr, nc));
                }
            }
        }
        false
    }

    fn find(parent: &mut [usize], x: usize) -> usize {
        if parent[x] != x {
            parent[x] = Self::find(parent, parent[x]);
        }
        parent[x]
    }

    fn union(parent: &mut [usize], size: &mut [usize], a: usize, b: usize) {
        let mut root_a = Self::find(parent, a);
        let mut root_b = Self::find(parent, b);
        if root_a == root_b {
            return;
        }
        if size[root_a] < size[root_b] {
            std::mem::swap(&mut root_a, &mut root_b);
        }
        parent[root_b] = root_a;
        size[root_a] += size[root_b];
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    fn check(row: i32, col: i32, cells: Vec<Vec<i32>>, expected: i32) {
        assert_eq!(
            Solution::latest_day_to_cross_bfs(row, col, cells.clone()),
            expected,
            "binary search + BFS"
        );
        assert_eq!(
            Solution::latest_day_to_cross_union_find(row, col, cells),
            expected,
            "reverse-time union-find"
        );
    }

    #[test]
    fn example_one() {
        check(
            2,
            2,
            vec![vec![1, 1], vec![2, 1], vec![1, 2], vec![2, 2]],
            2,
        );
    }

    #[test]
    fn example_two() {
        check(
            2,
            2,
            vec![vec![1, 1], vec![1, 2], vec![2, 1], vec![2, 2]],
            1,
        );
    }

    #[test]
    fn example_three() {
        check(
            3,
            3,
            vec![
                vec![1, 2],
                vec![2, 1],
                vec![3, 3],
                vec![2, 2],
                vec![1, 1],
                vec![1, 3],
                vec![2, 3],
                vec![3, 2],
                vec![3, 1],
            ],
            3,
        );
    }

    #[test]
    fn two_columns_and_alternate_routes() {
        check(
            3,
            2,
            vec![
                vec![2, 1],
                vec![2, 2],
                vec![1, 1],
                vec![3, 2],
                vec![1, 2],
                vec![3, 1],
            ],
            1,
        );
    }
}
