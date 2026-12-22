#![allow(dead_code)]
#[path="../app/calculate/mod.rs"] pub mod calculate;
#[path="../app/preset.rs"] pub mod preset;
mod app {
    pub use crate::{calculate,preset};
    #[derive(Clone,Copy)]
    pub struct SeedColor { pub rgba: [f32;4] }
}
use calculate::{sparse_km::{Grid,solve},util::{GenerationSettings,get_images}};
use std::time::Instant;
use calculate::{original_kernel,ImgDiffWeights,sparse_km::Answer};

fn original(g: &Grid) -> (Vec<usize>, f64) {
    let mut settings = GenerationSettings::default(uuid::Uuid::nil(), String::new());
    settings.sidelen = g.l as u32;
    settings.proximity_importance = g.p;
    let weights = ImgDiffWeights {
        source:g.src.to_vec(), target:g.dst.to_vec(), weights:g.w.to_vec(),
        sidelen:g.l, settings:&settings,
    };
    let start = Instant::now();
    let a = original_kernel(&weights, |_,_| true).unwrap();
    (a, start.elapsed().as_secs_f64()*1000.)
}

fn score(g:&Grid, a:&[usize]) -> i64 {
    let mut perm = a.to_vec();
    perm.sort_unstable();
    assert!(perm.into_iter().eq(0..g.src.len()));
    a.iter().enumerate().map(|(i,&j)| g.cost(i,j)).sum()
}

// Outside the timer. Use the original cost formula and check all columns on
// small cases. On large cases skip only whole square exteriors by an integer bound.
fn verify(g:&Grid, a:&Answer) -> i64 {
    let total = score(g,&a.assignment);
    assert!(a.v.iter().all(|&v| v<=0));
    assert_eq!(total,a.u.iter().sum::<i64>() + a.v.iter().sum::<i64>());
    let l = g.l;
    for (i,&j) in a.assignment.iter().enumerate() {
        let u = a.u[i];
        assert_eq!(u+a.v[j],g.cost(i,j));
        let mut r = l-1;
        if l>64 {
            while r>0 && (g.p*(r as i64).pow(2)).pow(2)>=u { r-=1; }
        }
        let (x,y) = (i%l,i/l);
        for b in y.saturating_sub(r)..=(y+r).min(l-1) {
            for k in b*l+x.saturating_sub(r)..=b*l+(x+r).min(l-1) {
                assert!(u+a.v[k]<=g.cost(i,k), "dual violation at {i},{k}");
            }
        }
    }
    total
}

// Exercise the same message and cancellation paths as the native window.
fn check_dispatch() {
    use calculate::{process, ProgressMsg, util::Algorithm};
    use std::sync::{Arc, atomic::AtomicBool};
    let src = image::open("presets/cat/source.png").unwrap().to_rgb8();
    let input = preset::UnprocessedPreset {
        name: "cat".into(), width: src.width(), height: src.height(), source_img: src.into_raw(),
    };
    let mut cfg = GenerationSettings::default(uuid::Uuid::nil(), "cat".into());
    cfg.sidelen = 32;
    cfg.proximity_importance = 52;
    let mut cancelled = false;
    process(input.clone(), cfg.clone(), &mut |m| {
        cancelled |= matches!(m, ProgressMsg::Cancelled);
    }, Arc::new(AtomicBool::new(true))).unwrap();
    assert!(cancelled);
    for algorithm in [Algorithm::Sparse, Algorithm::Optimal, Algorithm::Genetic] {
        cfg.algorithm = algorithm;
        let (s,t,w) = get_images(image::RgbImage::from_raw(input.width,input.height,
                                   input.source_img.clone()).unwrap(), &cfg).unwrap();
        let g=Grid{l:32,p:52,src:&s,dst:&t,w:&w};
        let mut done = false;
        let mut bidding = false;
        let mut checking = false;
        process(input.clone(), cfg.clone(), &mut |m| {
            use calculate::sparse_km::Progress;
            if let ProgressMsg::KmProgress(progress) = &m {
                match progress {
                    Progress::Bidding { .. } => bidding = true,
                    Progress::Matching { done, total, .. } => assert!(done < total),
                    Progress::Checking { .. } => checking = true,
                }
            }
            if let ProgressMsg::Done(result, cost) = m {
                assert_eq!(score(&g,&result.assignments), cost);
                if !matches!(algorithm, Algorithm::Genetic) { assert_eq!(cost,1267403001); }
                done = true;
            }
        }, Arc::new(AtomicBool::new(false))).unwrap();
        assert!(done);
        if matches!(algorithm, Algorithm::Sparse) { assert!(bidding && checking); }
    }
    // Exercise a cancellation between bidding and the first augmentation.
    let (s,t,w) = get_images(image::RgbImage::from_raw(input.width,input.height,
                              input.source_img).unwrap(), &cfg).unwrap();
    let g = Grid{l:32,p:52,src:&s,dst:&t,w:&w};
    let stop = AtomicBool::new(false);
    use std::sync::atomic::Ordering::Relaxed;
    let result = solve(&g,false,||stop.load(Relaxed),|progress| {
        if matches!(progress, calculate::sparse_km::Progress::Matching{..}) {
            stop.store(true,Relaxed);
        }
    });
    assert!(stop.load(Relaxed) && result.is_none());
    println!("Native dispatch, progress, reported costs and cancellation OK");
}

fn check() {
    check_dispatch();
    for p in [0,1,3200] {
        for w in [[0;4],[255;4],[0,1,254,255]] {
            for bits in 0..256 {
                let pixels: Vec<_> = (0..8).map(|k| {
                    let x = ((bits>>k)&1) as u8 * 255;
                    (x,x,x)
                }).collect();
                let g=Grid{l:2,p,src:&pixels[..4],dst:&pixels[4..],w:&w};
                let mut best = i64::MAX;
                for i in 0..4 {
                    for j in 0..4 {
                        for k in 0..4 {
                            if i!=j && j!=k && i!=k {
                                best=best.min(score(&g,&[i,j,k,6-i-j-k]));
                            }
                        }
                    }
                }
                assert_eq!(verify(&g,&solve(&g,true,||false,|_|{}).unwrap()),best);
            }
        }
    }
    println!("2304 binary cases vs all 24 permutations OK");
    let mut seed = 2026u64;
    let mut byte = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed>>32) as u8
    };
    for l in [3,4,6,8] {
        let n=l*l;
        for z in 0..100 {
            let pix:Vec<_> = (0..2*n).map(|_| (byte(),byte(),byte())).collect();
            let w:Vec<_> = (0..n).map(|_| byte() as i64).collect();
            let g=Grid{l,p:[0,1,26,800][z%4],src:&pix[..n],dst:&pix[n..],w:&w};
            let expected=score(&g,&original(&g).0);
            for warm in [false,true] {
                assert_eq!(verify(&g,&solve(&g,warm,||false,|_|{}).unwrap()),expected);
            }
        }
    }
    println!("400 random cases vs original KM with and without bidding OK");
    for (l,p,shift,best) in [(8,800,3,53760000),(64,100,9,65700000)] {
        let mut s=vec![(0,0,0);l*l];
        let mut t=s.clone();
        s[0]=(255,255,255);
        t[shift]=s[0];
        let g=Grid{l,p,src:&s,dst:&t,w:&vec![255;l*l]};
        let a=solve(&g,true,||false,|_|{}).unwrap();
        assert_eq!(verify(&g,&a),best);
        println!("L={l} fixed-radius counterexample OK, score={best}");
    }
}

fn load_image(name: &str) -> image::RgbImage {
    let path = std::path::Path::new(name);
    let path = if path.is_file() { path.to_owned() }
        else { format!("presets/{name}/source.png").into() };
    let img = image::open(path).unwrap().to_rgb8();
    if std::path::Path::new(name).is_file() {
        calculate::util::ensure_reasonable_size(img)
    } else { img }
}

fn main() {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0]=="--check" { check(); return; }
    if args[0]=="--suite" {
        args = ["cat,32,13,3,all","cat2,32,13,3,all","blackhole,32,13,3,all",
                "colorful,32,13,3,all","wisetree,32,13,3,all","cat,64,13,3,four",
                "cat,128,13,3,variants","cat2,128,13","blackhole,128,13",
                "colorful,128,13","wisetree,128,13","cat,192,13","cat,256,13","cat,64,0","cat,64,1","cat,64,50"]
            .into_iter().map(String::from).collect();
    }
    println!("image,L,slider,run,mode,ms,score,rounds,tree_steps,cached_edges");
    for arg in args {
        let v:Vec<_>=arg.split(',').collect();
        let name=v[0];
        let l:usize=v[1].parse().unwrap();
        let slider:i64=v[2].parse().unwrap();
        let runs:usize=v.get(3).unwrap_or(&"1").parse().unwrap();
        let modes: &[&str] = match v.get(4).copied().unwrap_or("optimized") {
            "four" => &["optimized","no_bid","original","serial"],
            "all" => &["optimized","no_bid","original"],
            "variants" => &["optimized","no_bid","serial"],
            "serial" => &["serial"],
            "optimized" => &["optimized"],
            _ => panic!("choose four, all, variants, serial or optimized"),
        };
        let count = modes.len();
        let (source,target) = name.split_once('+').unwrap_or((name,""));
        let src = load_image(source);
        let mut cfg=GenerationSettings::default(uuid::Uuid::nil(),name.to_owned());
        if !target.is_empty() { cfg.set_raw_target(load_image(target)); }
        cfg.sidelen=l as u32;
        cfg.proximity_importance=(slider as f32/(l as f32/128.0)) as i64;
        let (s,t,w)=get_images(src,&cfg).unwrap();
        let g=Grid{l,p:cfg.proximity_importance,src:&s,dst:&t,w:&w};
        let mut expected=None;
        for run in 1..=runs {
            for k in 0..count {
                let mode = modes[(k+run-1)%count];
                let (ms,value,rounds,steps,edges)=if mode=="original" {
                    let (a,ms)=original(&g);
                    (ms,score(&g,&a),0,0,0)
                } else {
                    let start=Instant::now();
                    let a = if mode=="serial" {
                        calculate::sparse_km::solve_with_workers(&g,true,1,||false,|_|{})
                    } else {
                        solve(&g,mode=="optimized",||false,|_|{})
                    }.unwrap();
                    let ms=start.elapsed().as_secs_f64()*1000.;
                    (ms,verify(&g,&a),a.rounds,a.steps,a.edges)
                };
                assert_eq!(*expected.get_or_insert(value),value);
                println!("{name},{l},{slider},{run},{mode},{ms:.3},{value},{rounds},{steps},{edges}");
            }
        }
    }
}
