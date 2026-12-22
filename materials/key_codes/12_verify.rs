// src/bin/measure.rs  L35-L55  c1cdd99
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
