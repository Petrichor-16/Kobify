// src/app/calculate/sparse_km.rs  L304-L321  c1cdd99
        report(Progress::Checking { round });
        // Full-graph check. A failed row gets a lower label, so its former
        // matched edge can no longer be tight. Reopen just that row.
        todo.clear();
        s.separate(g, &cancelled)?;
        for i in 0..n {
            let j = s.a[i];
            if s.u[i] + s.v[j] < g.cost(i, j) {
                s.owner[j] = n;
                s.a[i] = n;
                todo.push(i);
            }
        }
        if todo.is_empty() {
            return Some(Answer { assignment: s.a, u: s.u, v: s.v, steps: s.steps, rounds: round,
                               edges: s.rows.iter().map(Vec::len).sum()});
        }
    }
