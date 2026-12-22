// src/app/calculate/sparse_km.rs  L218-L237  c1cdd99
                let (mut best, mut second, mut j) = (i64::MAX, i64::MAX, n);
                for &(k, c) in &self.rows[i] {
                    let d = c - self.v[k];
                    if d < best || (d == best && self.owner[k] == n) {
                        second = best; best = d; j = k;
                    } else if d < second { second = d; }
                }
                self.v[j] -= second - best + eps;
                let old = self.owner[j];
                if old != n { self.a[old] = n; queue.push_back(old); }
                self.owner[j] = i; self.a[i] = j;
            }
            let high = *self.v.iter().max().unwrap();
            for v in &mut self.v { *v -= high; }
            // At eps=0 a winning bid leaves the row tight. Other columns
            // only become dearer until the row loses its winning column.
            for (u, row) in self.u.iter_mut().zip(&self.rows) {
                *u = row.iter().map(|&(j, c)| c - self.v[j]).min().unwrap();
            }
            if eps != 0 { self.separate(g, cancelled)?; }
