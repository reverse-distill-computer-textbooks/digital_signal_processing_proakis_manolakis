// Integer upsample–FIR–downsample with a full zero-padded filter tail.
fn phases(x:&[i64],h:&[i64],up:usize,down:usize)->Vec<i64>{
    assert!(!x.is_empty() && !h.is_empty() && up>0 && down>0);
    let banks:Vec<Vec<i64>>=(0..up).map(|q|h.iter().skip(q).step_by(up).copied().collect()).collect();
    (0..((x.len()-1)*up+h.len())).step_by(down).map(|t|{
        let (slot,phase)=(t/up,t%up);
        banks[phase].iter().enumerate().filter_map(|(i,c)|{
            slot.checked_sub(i).and_then(|j|x.get(j)).map(|v|v*c)
        }).sum()
    }).collect()
}
fn oracle(x:&[i64],h:&[i64],up:usize,down:usize)->Vec<i64>{
    let mut z=vec![0;(x.len()-1)*up+1];
    for (i,v) in x.iter().enumerate(){z[i*up]=*v;}
    let mut y=vec![0;z.len()+h.len()-1];
    for (i,v) in z.iter().enumerate(){
        for (j,c) in h.iter().enumerate(){y[i+j]+=v*c;}
    }
    y.into_iter().step_by(down).collect()
}
fn main(){
    let mut cases=0;
    for up in 1..=6{
        for down in 1..=6{
            for n in 1..=12{
                for m in 1..=11{
                    let x:Vec<_>=(0..n).map(|j|((j*j+3*n+up)%11)as i64-5).collect();
                    let h:Vec<_>=(0..m).map(|j|((j*j+3*m+down)%7)as i64-3).collect();
                    assert_eq!(phases(&x,&h,up,down),oracle(&x,&h,up,down));
                    cases+=1;
                }
            }
        }
    }
    println!("Resampler oracle matches: {cases}");
}
