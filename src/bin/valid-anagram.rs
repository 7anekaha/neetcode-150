// https://neetcode.io/problems/is-anagram/question?list=neetcode150

struct Solution;
fn main() {}

impl Solution {
    pub fn is_anagram(s: String, t: String) -> bool {
        if s.len() != t.len() {
            return false;
        }
        let mut count = [0; 26];
        for (c1, c2) in s.bytes().zip(t.bytes()) {
            count[(c1 - b'a') as usize] += 1;
            count[(c2 - b'a') as usize] -= 1;
        }
        count.iter().all(|&x| x == 0)
    }
}
