// https://neetcode.io/problems/duplicate-integer/question?list=neetcode150

use std::collections::HashSet;

struct Solution;
fn main(){}

impl Solution {
    pub fn has_duplicate(nums: Vec<i32>) -> bool {
        let mut map = HashSet::new();

        for n in nums{
            if map.contains(&n){
                return true;
            }
            map.insert(n);
        }

        false
    }
}


impl Solution {
    pub fn has_duplicate2(nums: Vec<i32>) -> bool {
        nums.len() != nums.iter().collect::<HashSet<_>>().len()
    }
}
