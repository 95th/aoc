#[derive(Clone)]
pub struct UnionFind {
    parent: Vec<usize>,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
        }
    }

    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let root_a = self.find(a);
        let root_b = self.find(b);
        if root_a == root_b {
            return false;
        }
        self.parent[root_a] = root_b;
        for i in 0..self.parent.len() {
            if self.parent[i] == root_a {
                self.parent[i] = root_b;
            }
        }
        true
    }

    pub fn find(&self, a: usize) -> usize {
        if self.parent[a] == a {
            a
        } else {
            self.find(self.parent[a])
        }
    }

    pub fn unioned(&self, a: usize, b: usize) -> bool {
        let root_a = self.find(a);
        let root_b = self.find(b);
        root_a == root_b
    }

    pub fn member_count(&self, a: usize) -> usize {
        let a = self.find(a);
        let mut count = 0;
        for i in 0..self.parent.len() {
            if self.unioned(a, i) {
                count += 1;
            }
        }
        count
    }
}
