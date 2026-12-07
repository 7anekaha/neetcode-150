struct Solution;
fn main() {}

impl Solution {
    pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {
        use std::collections::HashMap;

        let mut map = HashMap::new();
        for s in strs {
            let mut key = s.chars().collect::<Vec<char>>();
            key.sort_unstable();
            map.entry(key).or_insert(Vec::new()).push(s);
        }

        map.into_values().collect()

    }
}
