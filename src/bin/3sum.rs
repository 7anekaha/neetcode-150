struct Solution;
fn main() {}

impl Solution {
    pub fn three_sum(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
        use std::collections::HashSet;

        nums.sort();

        let mut solutions = HashSet::new();
        for i in 0..nums.len() {
            let mut l = i + 1;
            let mut r = nums.len() - 1;
            while l < r{

                let curr = nums[i] + nums[l] + nums[r];
                if curr == 0 {
                    let mut p = vec![nums[i], nums[l], nums[r]];
                    p.sort();
                    solutions.insert(p);
                }
                if curr <= 0 {
                    l += 1;
                } else {
                    r -= 1;
                }
            }
        }

        solutions.into_iter().collect()
    }
}
