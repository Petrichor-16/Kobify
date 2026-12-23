//! Untimed independent certificate from the project's full solver.
//! Every constraint is checked on the dense graph with the author's at().
#![allow(dead_code)]
use egui::ahash::AHasher;
use pathfinding::prelude::Weights;
#[path="../../Kobify/src/app/calculate/util.rs"] mod util;
#[path="../../Kobify/src/app/calculate/sparse_km.rs"] mod sparse_km;
mod app {pub mod calculate {pub enum ProgressMsg {}}}
use util::GenerationSettings;
include!("reference_cost.rs");
fn main(){
    println!("size,source,score,permutation,dual_sum,checked_constraints");
    for l in [64usize,128] {
        for name in ["wisetree","blackhole","cat","colorful"] {
            let mut cfg=GenerationSettings::default(uuid::Uuid::nil(),String::new());
            cfg.sidelen=l as u32;
            cfg.proximity_importance=(13f32/(l as f32/128.)) as i64;
            cfg.set_raw_target(util::ensure_reasonable_size(image::open("inputs/manba.jpg").unwrap().to_rgb8()));
            let src=image::open(format!("inputs/{name}.png")).unwrap().to_rgb8();
            let (source,target,weights)=util::get_images(src,&cfg).unwrap();
            let w=ImgDiffWeights{source,target,weights,sidelen:l,settings:&cfg};
            let g=sparse_km::Grid{l,p:cfg.proximity_importance,src:&w.source,dst:&w.target,w:&w.weights};
            let a=sparse_km::solve_with_workers(&g,true,1,||false,|_|{}).unwrap();
            let mut perm=a.assignment.clone();perm.sort_unstable();
            assert!(perm.into_iter().eq(0..l*l));
            let mut score=0i64;
            for i in 0..l*l {
                let j=a.assignment[i];
                assert_eq!(-w.at(i,j),a.u[i]+a.v[j]);
                score-=w.at(i,j);
                for j in 0..l*l {
                    assert!(a.u[i]+a.v[j]<=-w.at(i,j));
                }
            }
            let dual=a.u.iter().sum::<i64>()+a.v.iter().sum::<i64>();
            assert_eq!(score,dual);
            println!("{l},{name},{score},OK,{dual},{}",l.pow(4));
        }
    }
}
