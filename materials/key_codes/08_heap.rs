// src/app/calculate/sparse_km.rs  L102-L128  c1cdd99
            // A heap key is the path distance plus the edge's reduced cost.
            let base = shift - self.u[i];
            let mut relax = |j: usize, c: i64| {
                if self.visited[j] == stamp { return; }
                let key = base + c - self.v[j];
                if self.seen[j] != stamp || key < self.dist[j] {
                    self.seen[j] = stamp;
                    self.prev[j] = col;
                    self.dist[j] = key;
                    self.heap.push(Reverse((key, j)));
                }
            };
            if self.rows[i].is_empty() {
                for j in 0..n { relax(j, g.cost(i, j)); }
            } else {
                for &(j, c) in &self.rows[i] { relax(j, c); }
            }
            // Bound stale entries even on a dense fallback row.
            if self.heap.len() > 4 * n {
                self.heap.retain(|&Reverse((d, j))| self.visited[j] != stamp && d == self.dist[j]);
            }
            loop {
                let Reverse((d, j)) = self.heap.pop().expect("diagonal edges ensure a perfect matching");
                if self.visited[j] != stamp && d == self.dist[j] {
                    col = j; shift = d; break;
                }
            }
