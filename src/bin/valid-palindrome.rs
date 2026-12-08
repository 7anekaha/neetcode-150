struct Solution;
fn main() {}

impl Solution {
    pub fn is_palindrome(s: String) -> bool {
        let clean: Vec<u8> = s.bytes().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect();
        if clean.is_empty(){
            return true;
        }
        
        let mut l = 0 as usize;
        let mut r = clean.len()-1;

        while l < r  {
            if clean[l] != clean[r] {
                return false;
            }
            l += 1;
            r -= 1;
        }
        true
    }
}
