#![allow(dead_code)] // allow unused code for this whole crate

// leet code categories as mods
mod array;
mod binary_search;
mod bit;
mod deque;
mod dp;
mod graph;
mod hash;
mod heap;
mod list;
mod math;
mod sliding;
mod sliding_window;
mod stack;
mod string;
mod structs;
mod tree;

pub fn add(left: usize, right: usize) -> usize {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
