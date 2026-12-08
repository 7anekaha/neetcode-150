struct Solution;
fn main() {}

impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let mut result = vec![1i32; n];
        let mut left = 1;
        let mut right = 1;

        for i in 0..n {
            result[i] *= left;
            left *= nums[i];
            result[n-1-i] *= right;
            right *= nums[n-1-i];

        }
        result
    }
}
