// Unnormalized forward DFT, with negative phase.
use std::f64::consts::TAU;
type C = (f64,f64);
fn add(a:C,b:C)->C {(a.0+b.0,a.1+b.1)}
fn rotate(v:C,p:f64)->C {
    let (s,c)=p.sin_cos();
    (v.0*c-v.1*s,v.0*s+v.1*c)
}
fn fft(x:&[C])->Vec<C>{
    let n=x.len();
    assert!(n.is_power_of_two());
    if n==1{return x.to_vec();}
    let a=fft(&x.iter().step_by(2).copied().collect::<Vec<_>>());
    let b=fft(&x.iter().skip(1).step_by(2).copied().collect::<Vec<_>>());
    let mut result=vec![(0.0,0.0); n];
    for k in 0..n/2{
        let t=rotate(b[k],-TAU*k as f64/n as f64);
        result[k]=add(a[k],t);
        result[k+n/2]=add(a[k],(-t.0,-t.1));
    }
    result
}
fn main(){
    let mut cases=0;
    for n in [1,2,4,8,16,32,64]{
        for seed in 0..32{
            let x:Vec<C>=(0..n).map(|k|(((k*k+seed*k+3*seed)%19) as f64-9.0, ((k*seed+k+2*seed)%13) as f64-6.0)).collect();
            for (k,a) in fft(&x).into_iter().enumerate() {
                let b=x.iter().enumerate().fold((0.0,0.0),|acc,(j,&v)|add(acc,rotate(v,-TAU*(j*k) as f64/n as f64)));
                assert!((a.0-b.0).hypot(a.1-b.1)<1e-8);
            }
            cases+=1;
        }
    }
    println!("FFT oracle matches: {cases}");
}
