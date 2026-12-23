#![allow(dead_code)]
use std::{cmp::Reverse,collections::{BinaryHeap,VecDeque},time::Instant};
use egui::ahash::AHasher;
use pathfinding::prelude::Weights;
#[path="../../Kobify/src/app/calculate/util.rs"] mod util;
mod app {pub mod calculate {pub enum ProgressMsg {}}}
use util::GenerationSettings;
include!("kernels.rs");
type Matching = [Option<usize>];

// The dense KM solver has no separate feasibility scan. Apply the same
// nonnegative colour lower bound while finding row maxima and relaxing slacks.
#[inline(always)]
fn spatial(w:&ImgDiffWeights,i:usize,j:usize)->i64 {
    let l=w.sidelen;
    let dx=(i%l).abs_diff(j%l) as i64;
    let dy=(i/l).abs_diff(j/l) as i64;
    (w.settings.proximity_importance*(dx*dx+dy*dy)).pow(2)
}
fn initial_bound(w:&ImgDiffWeights,i:usize)->i64 {
    let mut best=w.at(i,i);
    for j in 0..w.columns(){
        if spatial(w,i,j)< -best { best=best.max(w.at(i,j)); }
    }
    best
}

// Only store column indices. No spatial exclusion in the global check.
fn seed(w:&ImgDiffWeights)->Vec<Vec<usize>> {
    let l=w.sidelen;
    (0..l*l).map(|i|{
        let (x,y)=(i%l,i/l);
        let mut row=Vec::new();
        for b in y.saturating_sub(2)..=(y+2).min(l-1) {
            for a in x.saturating_sub(2)..=(x+2).min(l-1) {row.push(b*l+a);}
        }
        row
    }).collect()
}
fn separate(w:&ImgDiffWeights,graph:&mut [Vec<usize>],lx:&mut [i64],ly:&[i64],xy:&mut Matching,yx:&mut Matching)->bool {
    let n=lx.len();
    let mut changed=false;
    let mut buf=Vec::new();
    for i in 0..n {
        if graph[i].is_empty(){continue;}
        buf.clear();
        for j in 0..n {
            let q=-w.at(i,j)+ly[j];
            if q < -lx[i] {buf.push((q,j));}
        }
        if buf.is_empty(){continue;}
        if buf.len()>8 {
            buf.select_nth_unstable_by_key(8,|&(q,j)|(q,(j+i*2593)%n));
            buf.truncate(8);
        }
        lx[i]=-buf.iter().map(|v|v.0).min().unwrap();
        if graph[i].len()+buf.len()>256 {graph[i].clear();}
        else {graph[i].extend(buf.iter().map(|v|v.1));}
        yx[xy[i].take().unwrap()]=None;
        changed=true;
    }
    changed
}

// Kobify V2 price schedule on the full graph. In maximization signs ly=-v.
// With every edge present, no intermediate sparse-graph repairs are necessary.
fn bid(w:&ImgDiffWeights,xy:&mut Matching,yx:&mut Matching)->(Vec<i64>,Vec<i64>){
    let n=w.rows();
    let coarse=w.sidelen>=160;
    let epsilons:&[i64]=if coarse {
        &[4194304,2097152,1048576,524288,262144,131072,131072,65536,65536,32768,32768,16384,8192,4096,2048,1024,256,64,16,4,1,0]
    }else{
        &[1048576,524288,262144,131072,65536,32768,16384,8192,4096,1024,256,64,16,4,1,0]
    };
    let mut ly=vec![0i64;n];
    for &eps in epsilons {
        xy.fill(None); yx.fill(None);
        let mut queue:VecDeque<_>=(0..n).collect();
        let limit=if !coarse {80} else if eps>=16384 {100} else {30};
        for _ in 0..limit*n {
            let Some(i)=queue.pop_front() else {break;};
            let (mut best,mut second,mut j)=(i64::MAX,i64::MAX,n);
            for k in 0..n {
                let d=ly[k]-w.at(i,k);
                if d<best || (d==best && yx[k].is_none()) {
                    second=best; best=d; j=k;
                }else if d<second {second=d;}
            }
            ly[j]+=second-best+eps;
            if let Some(old)=yx[j].replace(i){xy[old]=None;queue.push_back(old);}
            xy[i]=Some(j);
        }
        let offset=*ly.iter().min().unwrap();
        for p in &mut ly {*p-=offset;}
    }
    let lx=(0..n).map(|i|(0..n).map(|j|w.at(i,j)-ly[j]).max().unwrap()).collect();
    (lx,ly)
}

// Dense relaxation, lazy label shifts and a min-heap. Clear the workspace
// explicitly on each augmentation so the timestamp optimization stays off.
fn heap(w:&ImgDiffWeights)->Vec<usize>{
    let n=w.rows();
    let mut u:Vec<_>=(0..n).map(|i|(0..n).map(|j|-w.at(i,j)).min().unwrap()).collect();
    let mut v=vec![0i64;n];
    let mut a=vec![n;n];
    let mut owner=vec![n;n+1];
    let mut prev=vec![n;n];
    let mut dist=vec![i64::MAX;n];
    let mut visited=vec![false;n];
    let mut tree=Vec::new();
    let mut heap=BinaryHeap::new();
    for root in 0..n {
        owner[n]=root;
        tree.clear(); heap.clear(); visited.fill(false); dist.fill(i64::MAX);
        let (mut col,mut shift)=(n,0i64);
        loop {
            let i=owner[col];
            tree.push((col,shift));
            let base=shift-u[i];
            for j in 0..n {
                if visited[j]{continue;}
                let d=base-w.at(i,j)-v[j];
                if d<dist[j] {
                    prev[j]=col; dist[j]=d; heap.push(Reverse((d,j)));
                }
            }
            if heap.len()>4*n {heap.retain(|&Reverse((d,j))| !visited[j] && d==dist[j]);}
            loop {
                let Reverse((d,j))=heap.pop().unwrap();
                if !visited[j] && d==dist[j] {col=j;shift=d;break;}
            }
            if owner[col]==n {break;}
            visited[col]=true;
        }
        for &(j,t) in &tree {
            u[owner[j]]+=shift-t;
            if j<n {v[j]-=shift-t;}
        }
        while col!=n {
            let i=owner[prev[col]];
            owner[col]=i; a[i]=col; col=prev[col];
        }
    }
    a
}

fn main(){
    let args:Vec<_>=std::env::args().collect();
    let l:usize=args[1].parse().unwrap();
    let mut cfg=GenerationSettings::default(uuid::Uuid::nil(),String::new());
    cfg.sidelen=l as u32;
    cfg.proximity_importance=(13f32/(l as f32/128.)) as i64;
    cfg.set_raw_target(util::ensure_reasonable_size(image::open("inputs/manba.jpg").unwrap().to_rgb8()));
    let src=image::open(format!("inputs/{}.png",args[2])).unwrap().to_rgb8();
    let (source,target,weights)=util::get_images(src,&cfg).unwrap();
    let w=ImgDiffWeights{source,target,weights,sidelen:l,settings:&cfg};
    let f:fn(&ImgDiffWeights)->Vec<usize>=match args[3].as_str(){
        "original"=>original,"sparse"=>sparse,"auction"=>auction,"heap"=>heap,"prune"=>prune,_=>panic!()
    };
    let start=Instant::now();
    let a=f(&w);
    let ns=start.elapsed().as_nanos();
    let mut check=a.clone();check.sort_unstable();
    assert!(check.into_iter().eq(0..l*l));
    let score:i64=a.iter().enumerate().map(|(i,&j)|-w.at(i,j)).sum();
    println!("{ns},{score}");
}
