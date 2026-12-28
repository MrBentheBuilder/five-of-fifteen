//! Round-trip the second engine's graph key. Match against a graph
//! obtained by tracing backward from each consumer to its two producers.
mod key;
use std::collections::HashSet;
fn check(g:&[(u8,u8)],n:usize)->[u64;4]{
    let w=key::key(g);
    let mut a=w[0]as u128|((w[1]as u128)<<64);
    let mut b=w[2]as u128|((w[3]as u128)<<64);
    let mut tokens=vec![];
    while a!=0{assert_ne!(a&3,0);tokens.push(a as usize&3);a>>=2;}
    let k=tokens.len()/2;
    assert_eq!(k,g.len());assert_eq!(tokens.len(),2*k);
    let m=k-tokens.iter().filter(|&&t|t==2).count();
    let mut next=vec![[k;2];k];
    let mut cursor=m;
    for (i,&sym) in tokens.iter().enumerate(){
        assert!(i/2<cursor);
        next[i/2][i%2]=match sym{
            1=>k,
            2=>{cursor+=1;cursor-1},
            3=>{let j=(b&31)as usize;b>>=5;assert!(j>=m && j<cursor);j},
            _=>unreachable!(),
        };
    }
    assert_eq!(cursor,k);assert_eq!(b,0);
    let mut old=vec![[k;2];k];
    let mut sources=Vec::new();
    let mut raw=0;
    for j in 0..k{
        let mut r=0;
        for x in [g[j].0,g[j].1]{
            if let Some(i)=(0..j).rev().find(|&i|g[i].0==x||g[i].1==x){
                old[i][(g[i].1==x)as usize]=j;
            }else{r+=1;}
        }
        raw+=r;if r==2{sources.push(j);}
    }
    assert_eq!(raw,n);assert_eq!(m,sources.len());
    // Choose source bijection by propagation with backtracking. This does
    // not use the order routine, hash values or tie handling of the key.
    fn iso(q:usize,c:&[[usize;2]],o:&[[usize;2]],s:&[usize],map:&[usize],rev:&[usize])->bool{
        let k=o.len();
        if q==s.len(){return !map.contains(&k)&&!rev.contains(&k)}
        for &root in s{
            if rev[root]!=k{continue}
            let (mut a,mut b)=(map.to_vec(),rev.to_vec());let mut todo=vec![(q,root)];let mut ok=true;
            while let Some((x,y))=todo.pop(){
                if x==k||y==k{if x!=y{ok=false;break}continue}
                if a[x]==y{continue}
                if a[x]!=k||b[y]!=k{ok=false;break}
                a[x]=y;b[y]=x;todo.push((c[x][0],o[y][0]));todo.push((c[x][1],o[y][1]));
            }
            if ok&&iso(q+1,c,o,s,&a,&b){return true}
        }
        false
    }
    assert!(iso(0,&next,&old,&sources,&vec![k;k],&vec![k;k]));
    w
}
fn main(){
    let mut all=HashSet::new();
    let bytes=std::fs::read("../shared/lead/index.bin").unwrap();
    for row in bytes.chunks_exact(44){
        let g:Vec<_>=row[2..16].iter().map(|&v|(v/8,v%8)).collect();
        assert!(all.insert(check(&g,8)));
    }
    assert_eq!(all.len(),1333686);
    println!("{} distinct size-14 roots, decoded graphs all isomorphic",all.len());
    let mut seed=19760923u64;
    let mut pick=|r:u8|{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;(seed%(r as u64))as u8};
    for n in 9..=14u8{
        for _ in 0..10000{
            let mut g:Vec<_>=(0..n/2).map(|i|(2*i,2*i+1)).collect();
            if n%2==1{g.push((n-1,pick(n-1)))}
            while g.len()<3*n as usize-10{
                let x=pick(n);let y=pick(n);if x!=y{g.push((x,y))}
            }
            check(&g,n as usize);
        }
        println!("width {n} full source count, 10000 randomized circuits passed");
    }
}
