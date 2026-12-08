struct Solution;
fn main() {}

struct UnionFind{
    parent: Vec<i32>,
    rank: Vec<i32>,
    size: Vec<i32>
}

impl UnionFind {
    fn new(n: usize) -> Self {
        let mut parent = Vec::with_capacity(n);
        let rank = vec![1; n];
        let size = vec![1; n];
        for i in 0..n {
            parent.push(i as i32);
        }
        UnionFind { parent, rank, size }
    }

    fn find(&mut self, x: i32) -> i32 {
        if self.parent[x as usize] != x { // Path compression
            self.parent[x as usize] = self.find(self.parent[x as usize]);
        }
        self.parent[x as usize]
    }

    fn union(&mut self, x: i32, y: i32) {
        let rx = self.find(x);
        let ry = self.find(y);
        if rx != ry {
            if self.rank[rx as usize ] > self.rank[ry as usize] {
                self.parent[ry as usize] = rx;
                self.size[rx as usize] += self.size[ry as usize];
            } else {
                self.parent[rx as usize] = ry;
                self.size[ry as usize] += self.size[rx as usize];
            }
            if self.rank[rx as usize] == self.rank[ry as usize] {
                self.rank[ry as usize] += 1;
            }
        }
    }

    fn get_longest(&self) -> i32 {
        self.size.iter().max().cloned().unwrap_or(0)
    }
}


impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        use std::collections::HashMap;

        let mut uf = UnionFind::new(nums.len());
        let mut map = HashMap::new();
        let mut i = 0;
        for n in nums.iter() {
            if !map.contains_key(n) {
                map.insert(*n, i);
                i += 1;
            }
        }
        for n in nums.iter(){
            if let Some(&idx) = map.get(n) {
                if let Some(&prev_idx) = map.get(&(n-1)) {
                    uf.union(idx as i32, prev_idx as i32);
                }
                if let Some(&next_idx) = map.get(&(n+1)) {
                    uf.union(idx as i32, next_idx as i32);
                }
            }
        }

        uf.get_longest()

    }
}
