// src/app/calculate/sparse_km.rs  L260-L279  c1cdd99
    let r = 2;
    // With a weak spatial term try distant columns as well. Keep every diagonal.
    // The stride is coprime to n=l*l, so the seed has no duplicate columns.
    let scatter = g.p * l as i64 <= 160 && l >= 8;
    let stride = if l % 131 == 0 { 2 * l + 1 } else { 131 };
    for i in 0..n {
        let (x, y) = (i % l, i / l);
        let row = &mut s.rows[i];
        for b in y.saturating_sub(r)..=(y + r).min(l - 1) {
            for a in x.saturating_sub(r)..=(x + r).min(l - 1) {
                let mut j = b * l + a;
                if scatter && j != i {
                    j = (j * stride + i * 41) % n;
                    if j == i { continue; }
                }
                row.push((j, g.cost(i, j)));
            }
        }
        s.u[i] = row.iter().map(|e| e.1).min().unwrap();
    }
