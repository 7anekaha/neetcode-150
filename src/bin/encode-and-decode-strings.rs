struct Solution;
fn main() {}

impl Solution {
    pub fn encode(strs: Vec<String>) -> String {
        use std::fmt::Write;

        let mut encoded = String::new();
        for s in strs {
            write!(encoded, "{}#{}", s.len(), s).unwrap();
        }
        encoded
    }

    pub fn decode(s: String) -> Vec<String> {
        let mut decoded = Vec::new();
        let mut i = 0;
        while i < s.len() {
            let j = s[i..].find('#').unwrap() + i; // offset
            let len = s[i..j].parse::<usize>().unwrap();
            let start = j + 1;
            let end = start + len;
            decoded.push(s[start..end].to_string());
            i = end;
        }
        decoded
    }
}
