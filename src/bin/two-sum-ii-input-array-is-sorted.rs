struct Solution;
fn main() {}

impl Solution {
    pub fn two_sum(numbers: Vec<i32>, target: i32) -> Vec<i32> {
        let mut l = 0 as usize;
        let mut r = numbers.len() - 1;

        while l < r {
            let curr = numbers[l] + numbers[r];
            if curr == target {
                return vec![(l + 1) as i32, (r+1) as i32];
            }
            if curr > target {
                r -= 1;
            } else{
                l += 1;
            }
        }

    vec![0, 0]
    }
}
