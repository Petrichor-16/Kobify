// src/app/calculate/sparse_km.rs  L162-L177  c1cdd99
                        g.candidates(i, *u, |j, c| {
                            let q = c - v[j];
                            if q < *u { buf.push((q, j)); }
                        });
                        if buf.is_empty() { continue; }
                        if buf.len() > ADD {
                            // Spread tied costs across columns on low-contrast images.
                            buf.select_nth_unstable_by_key(ADD, |&(q, j)| (q, (j + i * 2593) % n));
                            buf.truncate(ADD);
                        }
                        *u = buf.iter().map(|e| e.0).min().unwrap();
                        if row.len() + buf.len() > ROW_LIMIT {
                            *row = Vec::new();
                        } else {
                            row.extend(buf.iter().map(|&(q, j)| (j, q + v[j])));
                        }
