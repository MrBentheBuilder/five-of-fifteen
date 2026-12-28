// A global canonical construction path. Never treat a rejected edge as a local impossibility.
fn scores(g:&[G],n:usize)->([u64;15],[u64;15],[bool;15]){
    let mut lo=[0u64;15];
    let mut hi=[0u64;15];
    // The two exits have distinguished order. A terminal exit always has the same seed.
    let mut code=[0u64;15];
    let mut same=[false;15];
    for (i,&(a,b)) in g.iter().enumerate().rev(){
        let s=1u64<<i;
        lo[a]|=s;lo[b]=lo[a];
        hi[b]|=s;hi[a]=hi[b];
        let h=(code[a].rotate_left(19)^code[b]).wrapping_mul(0x72f8a513a5e569ef).wrapping_add(0x36ffa93586a90df7);
        code[a]=h;code[b]=h;
    }
    let mut used=0u16;
    for &(a,b) in g {
        let pair=(1<<a)|(1<<b);
        if pair&used==0 {same[a]=true;same[b]=true;}
        used|=pair;
    }
    let mut ok=[false;15];
    for i in 0..n{
        ok[i]=if n==9{
            same[i] && hi[i].count_ones()==3
        }else{
            lo[i].count_ones()==3 && (n>10 || (0..n).any(|j|same[j]&&hi[j].count_ones()==3&&hi[j]&lo[i]==0))
        };
    }
    (code,lo,ok)
}
#[inline]
fn canonical(g:&[G],n:usize,y:usize)->bool{
    let (c,_,ok)=scores(g,n);
    ok[y] && !(0..n).any(|i|ok[i] && c[i]<c[y])
}
