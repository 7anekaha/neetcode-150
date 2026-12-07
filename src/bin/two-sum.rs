struct Solution;
fn main() {}

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        use std::collections::HashMap;
        let mut seen = HashMap::new();
        for (i, &n) in nums.iter().enumerate() {
            let d = target - n;
            if let Some(&j) = seen.get(&d) {
                return vec![j as i32, i as i32];
            } else {
                seen.insert(n, i);
            }
        }
        vec![]
    }
}

