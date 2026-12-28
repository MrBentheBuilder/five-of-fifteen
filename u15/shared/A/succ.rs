// A stand-alone, exact ordered-successor traversal certificate.
// For valid selectors on 8..14 inputs of size 3*n-10, with no skipped inputs.
// Strictly distinguish low and high exits. Every source gate is a fresh pair.
// Ordering hashes only restrict the permutation loop. No graph is merged on a hash.
type Graph = [[u8;2];33];
#[inline(always)]
fn walk(adj:&Graph,sources:&[(u64,u8)],best:&mut[u8;64]){
  let mut names=[0u8;33];
  let mut queue=[0u8;32];
  let mut code=[0u8;64];
  let mut count=0;
  for &(_,r) in sources{
    queue[count]=r;
    count+=1;
    names[r as usize]=count as u8;
  }
  let mut i=0;
  while i<count {
    let g=queue[i] as usize;
    for (k,v) in adj[g].into_iter().enumerate(){
       if v==0 {continue;}
       let nm=&mut names[v as usize];
       if *nm==0{
          queue[count]=v;
          count+=1;
          *nm=count as u8;
       }
       code[2*i+k]=*nm;
    }
    i+=1;
  }
  if code < *best{*best=code;}
}
fn tiebreak(adj:&Graph,sources:&mut[(u64,u8)],mut at:usize,best:&mut [u8;64]){
  while at+1<sources.len() && sources[at].0!=sources[at+1].0{at+=1;}
  if at+1>=sources.len(){walk(adj,sources,best);return;}
  for j in at..sources.len(){
    if sources[j].0!=sources[at].0 {break;}
    sources.swap(j,at);
    tiebreak(adj,sources,at+1,best);
    sources.swap(j,at);
  }
}
pub fn successor(g:&[(usize,usize)])->[u8;64]{
  let k=g.len();assert!((14..=32).contains(&k) && (k+10)%3==0);
  let mut adj=[[0u8;2];33];
  let mut dig=[0u64;33];
  let mut next=[0u8;14];
  let mut src=u32::MAX;
  for (i,&(a,b)) in g.iter().enumerate().rev(){
     let pair=[next[a],next[b]];
     adj[i+1]=pair;
     next[a]=(i+1) as u8;
     next[b]=(i+1) as u8;
     let mut val=0xace9001u64;
     for v in pair{
        if v!=0 {src &= !(1u32<<(v-1));}
        val=(val^dig[v as usize]).wrapping_mul(0x9e3779b185ebca87).rotate_left(27);
     }
     dig[i+1]=val;
  }
  src &= u32::MAX>>(32-k);
  let mut source=[(0u64,0u8);7];
  let mut m=0;
  while src!=0{
     let i=src.trailing_zeros() as usize + 1;
     src &= src-1;
     source[m]=(dig[i],i as u8);m+=1;
  }
  source[..m].sort_unstable_by_key(|v|v.0);
  let mut best=[255u8;64];
  tiebreak(&adj,&mut source[..m],0,&mut best);
  best
}
// Key format by network width. n is implicit when the table uses separate widths.
// Each gate contributes two symbols in low then high order.
// Freshly discovered target = 0 bit. Terminal = 10. Revisit = 11 + five-bit target minus one.
// Since targets are numbered by first sight after m initial sources, this code decodes uniquely.
// Bits stream low-to-high, with little-endian payloads.
pub fn packed(g:&[(usize,usize)])->[u64;4]{
    let k=g.len();
    let z=successor(g);
    let mut bits=[0u64;4];let mut pos=0;
    let mut seen=0u32;
    for &x in &z[..2*k]{
        let (value,size)=if x==0 {(1u64,2)}
        else if seen & (1u32<<(x-1))==0{seen|=1u32<<(x-1);(0,1)}
        else{(3|((x-1) as u64)<<2,7)};
        let r=pos%64;
        bits[pos/64]|=value<<r;
        if r+size>64{ bits[pos/64+1]|=value>>(64-r); }
        pos+=size;
    }
    // Within this size family the count is <=228 bits, leaving room for an explicit size tag.
    assert!(pos<=248);
    bits[3]|=(k as u64)<<56;
    bits
}
