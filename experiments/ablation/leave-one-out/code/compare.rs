#![allow(dead_code)]
#[path="../Kobify/src/app/calculate/mod.rs"] pub mod calculate;
#[path="../Kobify/src/app/preset.rs"] pub mod preset;
mod app {
    pub use crate::{calculate,preset};
    #[derive(Clone,Copy)]
    pub struct SeedColor { pub rgba: [f32;4] }
}
use calculate::{ProgressMsg,util::{Algorithm,GenerationSettings}};
use std::{time::Instant,sync::{Arc,atomic::AtomicBool}};
use std::sync::OnceLock;
static STATS:OnceLock<(usize,usize,usize)>=OnceLock::new();
fn record(steps:usize,rounds:usize,edges:usize){ STATS.set((steps,rounds,edges)).unwrap(); }
fn main(){
    let mode=if cfg!(full){"full"}else if cfg!(no_sparse){"no_sparse"}else if cfg!(no_auction){"no_auction"}else if cfg!(no_heap){"no_heap"}else if cfg!(no_prune){"no_prune"}else{panic!()};
    let a:Vec<_>=std::env::args().collect();
    let l:usize=a[1].parse().unwrap();
    let src=image::open(format!("inputs/{}.png",a[2])).unwrap().to_rgb8();
    let dst=image::open("inputs/manba.jpg").unwrap().to_rgb8();
    let factor=512.0_f32/(dst.width().max(dst.height()) as f32);
    let dst=image::imageops::resize(&dst,(dst.width() as f32*factor).round() as u32,
        (dst.height() as f32*factor).round() as u32,image::imageops::FilterType::Lanczos3);
    let mut cfg=GenerationSettings::default(uuid::Uuid::nil(),"test".into());
    cfg.set_raw_target(dst);
    cfg.sidelen=l as u32;
    cfg.proximity_importance=(13f32/(l as f32/128.)) as i64;
    {cfg.algorithm=Algorithm::Sparse;}
    let input=preset::UnprocessedPreset{name:a[2].clone(),width:src.width(),height:src.height(),source_img:src.clone().into_raw()};
    let mut result=None;
    let mut reported:Option<i64>=None;
    let cancel=Arc::new(AtomicBool::new(false));
    let settings=cfg.clone();
    let start=Instant::now();
    calculate::process(input,settings,&mut |m|match std::hint::black_box(m) {
        ProgressMsg::Done(p,score)=>{result=Some((start.elapsed().as_nanos(),p.assignments));reported=Some(score);},
        _=>()
    },cancel).unwrap();
    let (ns,a)=result.unwrap();
    let (s,t,w)=calculate::util::get_images(src,&cfg).unwrap();
    let mut perm=a.clone();perm.sort_unstable();assert!(perm.into_iter().eq(0..l*l));
    let sq=|x:u8,y:u8|(i64::from(x)-i64::from(y)).pow(2);
    let score:i64=a.iter().enumerate().map(|(i,&j)| {
        let spatial=((i%l).abs_diff(j%l) as i64).pow(2)+((i/l).abs_diff(j/l) as i64).pow(2);
        w[i]*(sq(t[i].0,s[j].0)+sq(t[i].1,s[j].1)+sq(t[i].2,s[j].2))+(spatial*cfg.proximity_importance).pow(2)
    }).sum();
    if let Some(v)=reported {assert_eq!(v,score);}
    let (steps,rounds,edges)=STATS.get().unwrap(); println!("{mode},{ns},{score},{steps},{rounds},{edges}");
}
