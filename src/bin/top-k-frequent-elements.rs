struct Solution;
fn main() {}

impl Solution {
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        use std::collections::HashMap;

        let freq = nums.iter().fold(HashMap::new(), |mut acc, n| {
            acc.entry(n).and_modify(|v| *v += 1).or_insert(1);
            acc
        });

        let mut freq_vec = freq.into_iter().collect::<Vec<_>>();

        freq_vec.sort_unstable_by(|a, b| b.1.cmp(&a.1));
        freq_vec.into_iter().take(k as usize).map(|(n, _)| *n).collect()
    }

}
