//! Minimum-cost perfect matching with an active edge set.
//! u[i] + v[j] <= C(i,j). A matched edge must be tight.
//! A round ends with either a full-graph certificate or new edges to repair.
use std::{cmp::Reverse, collections::BinaryHeap};

pub type Rgb = (u8, u8, u8);
pub struct Grid<'a> {
    pub l: usize, pub p: i64, pub src: &'a [Rgb], pub dst: &'a [Rgb], pub w: &'a [i64],
}

impl Grid<'_> {
    #[inline(always)]
    pub fn cost(&self, i: usize, j: usize) -> i64 {
        let l = self.l;
        super::heuristic(((i % l) as u16, (i / l) as u16), ((j % l) as u16, (j / l) as u16),
                         self.dst[i], self.src[j], self.w[i], self.p)
    }

    // The open ball p^2*d^4 < u contains every possible violating column (v <= 0).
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
}

// Each count describes its own phase. There is no fixed number of KM rounds.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub enum Progress {
    Bidding { phase: usize, phases: usize },
    Matching { round: usize, done: usize, total: usize, steps: usize },
    Checking { round: usize },
}

pub struct Answer {
    pub assignment: Vec<usize>, pub u: Vec<i64>, pub v: Vec<i64>,
    pub rounds: usize, pub steps: usize, pub edges: usize,
}

const ROW_LIMIT: usize = 256;
const ADD: usize = 8;
type Edge = (usize, i64);
struct State {
    // a maps target -> source. owner is its inverse. n denotes a free vertex.
    u: Vec<i64>,
    v: Vec<i64>,
    owner: Vec<usize>,
    a: Vec<usize>,
    // Empty row means evaluate all columns on demand, not an infeasible row.
    rows: Vec<Vec<Edge>>,
    // Search workspace reused across augmentations. epoch avoids clearing n labels.
    prev: Vec<usize>, dist: Vec<i64>, visited: Vec<usize>, seen: Vec<usize>,
    tree: Vec<(usize, i64)>, heap: BinaryHeap<Reverse<(i64, usize)>>,
    epoch: usize, steps: usize,
    workers: usize,
}

impl State {
    fn new(n: usize, workers: usize) -> Self {
        Self {
            u: vec![0; n], v: vec![0; n], owner: vec![n; n + 1], a: vec![n; n],
            rows: vec![Vec::new(); n], prev: vec![n; n], dist: vec![0; n],
            visited: vec![0; n], seen: vec![0; n], tree: Vec::new(), heap: BinaryHeap::new(),
            epoch: 0, steps: 0, workers,
        }
    }

    // An augmenting path search. Use distance labels with a shared slack offset.
    fn augment(&mut self, g: &Grid<'_>, root: usize, cancelled: &impl Fn() -> bool,
               mut update: impl FnMut(usize)) -> Option<()> {
        let n = self.a.len();
        self.owner[n] = root;
        self.epoch += 1;
        let stamp = self.epoch;
        self.tree.clear();
        self.heap.clear();
        let mut col = n;
        let mut shift = 0;
        loop {
            self.steps += 1;
            if self.steps % 256 == 0 {
                if cancelled() { return None; }
                update(self.steps);
            }
            let i = self.owner[col];
            self.tree.push((col, shift));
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
            if self.owner[col] == n { break; }
            self.visited[col] = stamp;
        }
        // Each vertex accumulates only the shifts after it entered the tree.
        for &(j, t) in &self.tree {
            self.u[self.owner[j]] += shift - t;
            if j < n { self.v[j] -= shift - t; }
        }
        while col != n {
            let i = self.owner[self.prev[col]];
            self.owner[col] = i;
            self.a[i] = col;
            col = self.prev[col];
        }
        Some(())
    }

    // For fixed column prices the rows can be checked independently.
    // Only violated rows lose their match, all other tight edges survive.
    fn separate(&mut self, g: &Grid<'_>, cancelled: &(impl Fn() -> bool + Sync)) -> Option<()> {
        let n = self.a.len();
        let v = &self.v;
        let chunk = n.div_ceil(self.workers).max(512);
        std::thread::scope(|scope| {
            for (part, (rows, labels)) in self.rows.chunks_mut(chunk)
                .zip(self.u.chunks_mut(chunk)).enumerate() {
                let check = move || {
                    let mut buf = Vec::new();
                    for (k, (row, u)) in rows.iter_mut().zip(labels).enumerate() {
                        if k % 32 == 0 && cancelled() { return; }
                        if row.is_empty() { continue; } // already dense
                        let i = part * chunk + k;
                        buf.clear();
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
                    }
                };
                if chunk >= n {
                    check();
                } else {
                    scope.spawn(check);
                }
            }
        });
        if cancelled() { None } else { Some(()) }
    }

    // Approximate column prices by bidding for cheap columns. This is a bounded
    // warm start only: rebuild feasible labels before exact augmentations.
    fn price(&mut self, g: &Grid<'_>, cancelled: &(impl Fn() -> bool + Sync), report: &mut impl FnMut(Progress)) -> Option<()> {
        use std::collections::VecDeque;
        let n = self.a.len();
        // At most 23 expansions of 8 edges on top of a 5x5 seed, below ROW_LIMIT.
        let wide = g.p * g.l as i64 <= 160;
        // Custom targets have full colour weights everywhere. On large grids,
        // repeat coarse bidding after adding edges, before fine price changes.
        let coarse = !wide && g.l >= 160 && g.w.iter().all(|&w| w == 255);
        let scales: &[i64] = if wide {
            &[4194304, 2097152, 1048576, 524288, 262144, 131072, 65536, 32768, 16384, 8192,
              4096, 2048, 1024, 512, 256, 128, 64, 32, 16, 8, 4, 2, 1, 0]
        } else if coarse {
            &[4194304, 2097152, 1048576, 524288, 262144, 131072, 131072, 65536, 65536,
              32768, 32768, 16384, 8192, 4096, 2048, 1024, 256, 64, 16, 4, 1, 0]
        } else {
            &[1048576, 524288, 262144, 131072, 65536, 32768, 16384, 8192, 4096, 1024, 256, 64, 16, 4, 1, 0]
        };
        for (phase, &eps) in scales.iter().enumerate() {
            report(Progress::Bidding { phase: phase + 1, phases: scales.len() });
            self.owner.fill(n);
            self.a.fill(n);
            let mut queue: VecDeque<_> = (0..n).collect();
            let budget = if !coarse { 80 } else if eps >= 16384 { 100 } else { 30 };
            for bid in 0..budget * n {
                let Some(i) = queue.pop_front() else { break; };
                if bid % 1024 == 0 && cancelled() { return None; }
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
        }
        Some(())
    }
}

pub fn solve(g: &Grid<'_>, warm: bool, cancelled: impl Fn() -> bool + Sync,
             report: impl FnMut(Progress)) -> Option<Answer> {
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8);
    solve_with_workers(g, warm, workers, cancelled, report)
}

pub(crate) fn solve_with_workers(
    g: &Grid<'_>, warm: bool, workers: usize,
    cancelled: impl Fn() -> bool + Sync, mut report: impl FnMut(Progress),
) -> Option<Answer> {
    if cancelled() { return None; }
    let n = g.src.len();
    let mut s = State::new(n, workers);
    if (0..n).all(|i| g.cost(i, i) == 0) {
        return Some(Answer { assignment: (0..n).collect(), u: s.u, v: s.v, steps: 0, rounds: 0, edges: 0});
    }
    let l = g.l;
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
    if warm { s.price(g, &cancelled, &mut report)?; }
    // Keep all tight assignments from the final auction and complete the rest.
    let mut todo: Vec<_> = (0..n).filter(|&i| s.a[i] == n).collect();
    // Distribute roots across the image instead of exhausting a corner first.
    let mut seed = 12345u64;
    for k in (1..todo.len()).rev() {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        todo.swap(k, ((seed >> 32) as usize) % (k + 1));
    }
    for round in 1.. {
        let total = todo.len();
        let mut last = std::time::Instant::now();
        if total > 0 {
            report(Progress::Matching { round, done: 0, total, steps: s.steps });
        }
        for (done, &i) in todo.iter().enumerate() {
            if cancelled() { return None; }
            s.augment(g, i, &cancelled, |steps| {
                if last.elapsed().as_millis() >= 150 {
                    report(Progress::Matching { round, done, total, steps });
                    last = std::time::Instant::now();
                }
            })?;
        }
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
    unreachable!()
}
