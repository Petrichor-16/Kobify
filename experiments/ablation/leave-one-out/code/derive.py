"""Produce independent leave-one-out solvers from the unedited Kobify solver."""
from pathlib import Path
import os
os.chdir(Path(__file__).resolve().parents[1])
base=Path('Kobify/src/app/calculate')
source=(base/'sparse_km.rs').read_text(encoding='utf8')
assert source==(Path('..')/base/'sparse_km.rs').read_text(encoding='utf8')
module=(Path('..')/base/'mod.rs').read_text(encoding='utf8')
def once(text,a,b):
    assert text.count(a)==1,a
    return text.replace(a,b)
def section(text,a,b,new):
    start=text.index(a)
    return text[:start]+new+text[text.index(b,start):]
def variant(name,content):
    global module
    (base/(name+'.rs')).write_text(content,encoding='utf8')
    module=once(module,'pub mod sparse_km;',f'#[cfg_attr({name}, path="{name}.rs")]\npub mod sparse_km;')
# V2 provides the cold-start switch. No initial matching, zero column labels.
module=once(module,'sparse_km::solve(&grid, true,','sparse_km::solve(&grid, !cfg!(no_auction),')
module=once(module,'debug_assert_eq!(score, answer.u.iter()', 'assert_eq!(score, answer.u.iter()')
module=once(module,'        log::debug!("KM rounds','''        #[cfg(measure)]
        crate::record(answer.steps,answer.rounds,answer.edges);
        log::debug!("KM rounds''')
# No spatial bound. All implicit columns must be inspected during separation.
plain=section(source,'    // The open ball','\n}\n\n// Each count','''    fn candidates(&self, i: usize, _u: i64, mut visit: impl FnMut(usize,i64)) {
        for j in 0..self.src.len() { visit(j,self.cost(i,j)); }
    }''')
variant('no_prune',plain)
# Upstream process_optimal uses linear minimum slack and explicit dual updates.
# Use the minimization sign convention and evaluate only active edges on sparse rows.
linear=section(source,'    // An augmenting path search','    // For fixed column prices','''    fn augment(&mut self, g: &Grid<'_>, root: usize, cancelled: &impl Fn() -> bool,
               mut update: impl FnMut(usize)) -> Option<()> {
        let n=self.a.len();
        self.owner[n]=root;
        self.visited.fill(0);
        self.dist.fill(i64::MAX/2);
        self.tree.clear();
        let mut col=n;
        loop {
            self.steps+=1;
            if self.steps%256==0 {
                if cancelled() {return None;}
                update(self.steps);
            }
            let i=self.owner[col];
            self.tree.push((col,0));
            let mut relax=|j:usize,c:i64| {
                if self.visited[j]!=0 {return;}
                let d=c-self.u[i]-self.v[j];
                if d<self.dist[j] {self.dist[j]=d;self.prev[j]=col;}
            };
            if self.rows[i].is_empty() {
                for j in 0..n {relax(j,g.cost(i,j));}
            } else {
                for &(j,c) in &self.rows[i] {relax(j,c);}
            }
            let (mut delta,mut next)=(i64::MAX,n);
            for j in 0..n {
                if self.visited[j]==0 && self.dist[j]<delta {
                    delta=self.dist[j]; next=j;
                }
            }
            assert!(delta>=0 && delta<i64::MAX/4);
            if delta>0 {
                for &(j,_) in &self.tree {self.u[self.owner[j]]+=delta;}
                for j in 0..n {
                    if self.visited[j]!=0 {self.v[j]-=delta;} else {self.dist[j]-=delta;}
                }
            }
            col=next;
            if self.owner[col]==n {break;}
            self.visited[col]=1;
        }
        while col!=n {
            let i=self.owner[self.prev[col]];
            self.owner[col]=i;
            self.a[i]=col;
            col=self.prev[col];
        }
        Some(())
    }

''')
linear=linear.replace('epoch avoids clearing n labels.', 'clear all flags on every augmentation.')
variant('no_heap',linear)
# Empty rows select V2's dense g.cost fallback. Retain the spatial lower bound
# without storing a restricted graph. v<=0 makes both search cutoffs safe.
dense=section(source,'    let l = g.l;\n    let r = 2;', '    if warm { s.price','''    // No seeded edges or row caches. Compute row minima on the implicit graph.
    for i in 0..n {
        let mut best=g.cost(i,i);
        g.candidates(i,best,|_,c| best=best.min(c));
        s.u[i]=best;
    }
''')
dense=once(dense,'                for &(k, c) in &self.rows[i] {','''                // The worse of two distinct columns bounds the second minimum.
                // Include ties to reproduce exhaustive row-major bidding exactly.
                let other=if i+1<n {i+1} else {i-1};
                let bound=(g.cost(i,i)-self.v[i]).max(g.cost(i,other)-self.v[other]);
                g.candidates(i,bound+1,|k,c| {''')
dense=once(dense,'                }\n                self.v[j] -=','                });\n                self.v[j] -=')
dense=section(dense,'            for (u, row) in self.u.iter_mut()', '        }\n        Some(())\n    }\n}', '''            for (i,u) in self.u.iter_mut().enumerate() {
                let mut best=g.cost(i,i)-self.v[i];
                g.candidates(i,best,|j,c| best=best.min(c-self.v[j]));
                *u=best;
            }
''')
dense=once(dense,'        s.separate(g, &cancelled)?;', '        // Complete graph has no missing edges to insert.')
dense=once(dense,'                s.owner[j] = n;', '                panic!("dense graph lost tight edge");\n                s.owner[j] = n;')
dense=section(dense,'                panic!("dense graph lost tight edge");','            }\n        }\n        if todo.is_empty()', '                panic!("dense graph lost tight edge");\n')
variant('no_sparse',dense)
(base/'mod.rs').write_text(module,encoding='utf8')
