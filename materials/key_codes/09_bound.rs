// src/app/calculate/sparse_km.rs  L20-L39  c1cdd99
    fn candidates(&self, i: usize, u: i64, mut visit: impl FnMut(usize, i64)) {
        if u <= 0 { return; }
        let l = self.l;
        let (x, y) = (i % l, i / l);
        let mut r = 0;
        while r + 1 < l && (self.p * ((r + 1) as i64).pow(2)).pow(2) < u { r += 1; }
        for b in y.saturating_sub(r)..=(y + r).min(l - 1) {
            let dy2 = (b.abs_diff(y) as i64).pow(2);
            for a in x.saturating_sub(r)..=(x + r).min(l - 1) {
                let spatial = (self.p * (dy2 + (a.abs_diff(x) as i64).pow(2))).pow(2);
                if spatial >= u { continue; }
                let j = b * l + a;
                let (dr, dg, db) = self.dst[i];
                let (sr, sg, sb) = self.src[j];
                let sq = |x: u8, y: u8|(x as i64 - y as i64).pow(2);
                let c = spatial + self.w[i] * (sq(dr, sr) + sq(dg, sg) + sq(db, sb));
                visit(j, c);
            }
        }
    }
