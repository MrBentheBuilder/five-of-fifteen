//! Standalone exceptional family verifier. No comparator code is imported.
//! From this source's directory, rustc --edition=2021 -Copt-level=3 -Ctarget-cpu=native challenge.rs
//! then ./challenge.exe ../../cores/lead
use std::io::{BufReader,BufRead};
use std::time::Instant;
use std::fs::File;
use std::path::Path;

const W:usize=14;
const G:usize=32;
const S:usize=71; // up to 13+2*29
type Gates=[(usize,usize);G];
type Rows<const B:usize>=[[u64;B];W];

fn seed<const B:usize>(n:usize,k:u32)->(Rows<B>,[u64;B]){
    let mut a=[[0;B];W];
    let mut mask=[0;B];
    let mut cnt=0;
    for x in 0usize..1<<n {
        if x.count_ones()!=k{continue}
        let b=cnt/64;let bit=1u64<<(cnt%64);
        for j in 0..n {if x>>j&1!=0 {a[j][b]|=bit;}}
        mask[b]|=bit;
        cnt+=1;
    }
    (a,mask)
}
#[inline(always)]
fn ce<const B:usize>(r:&mut Rows<B>,(x,y):(usize,usize)) {
    for j in 0..B {
        let a=r[x][j];
        let b=r[y][j];
        r[x][j]=a&b;
        r[y][j]=a|b;
    }
}
fn selected<const B:usize>(g:&[(usize,usize)],n:usize,seed:&(Rows<B>,[u64;B]))->usize{
    let mut r=seed.0;
    for &gate in g {ce(&mut r,gate)}
    let mut ans=0;
    for w in 0..n {
        if r[w]==seed.1 {ans|=1usize<<w;}
        else {assert_eq!(r[w],[0;B]);}
    }
    assert_eq!(ans.count_ones(),5);
    ans
}

// An outside wire is initially compared with a sequence of distinct old edge
// segments. For every such segment, inject a one and actually run the rest of
// the old network. The segment's 'bad' mask records rows where it was zero but
// that injection made some unselected output high.
#[derive(Copy,Clone)]
struct Edge<const B:usize> {
    wire:usize,
    before:u32, // gates that must execute before probing this edge
    after:u32,  // gate which must be postponed or zero for a terminal
    pass:[u64;B],
    bad:[u64;B],
}
impl<const B:usize> Edge<B>{
    const EMPTY:Self=Self{wire:0,before:0,after:0,pass:[0;B],bad:[0;B]};
    #[inline(always)]
    fn probe(wire:usize,before:u32,now:&Rows<B>,suffix:&[(usize,usize)],n:usize,out:usize,valid:[u64;B])->Self{
        let pass=now[wire];
        let mut trial=*now;
        trial[wire]=valid;
        for &gate in suffix {ce(&mut trial,gate)}
        let mut bad=[0;B];
        let mut bits=((1usize<<n)-1)^out;
        while bits!=0 {
            let j=bits.trailing_zeros() as usize;bits&=bits-1;
            for t in 0..B {bad[t]|=trial[j][t];}
        }
        for t in 0..B {bad[t]&=!pass[t];}
        Self{wire,before,after:0,pass,bad}
    }
}

// Verify path contacts from each input separately. Deliberately use the
// literal prefix definition of a pair of untouched operands.
fn alternative(g:&[(usize,usize)])->bool{
    let mut highs=[0u32;10];
    let mut lows=[0u32;10];
    for orig in 0..10 {
        let (mut hi,mut lo)=(orig,orig);
        for (j,&(x,y)) in g.iter().enumerate(){
            if hi==x||hi==y {highs[orig]|=1<<j;hi=y;}
            if lo==x||lo==y {lows[orig]|=1<<j;lo=x;}
        }
        assert!(highs[orig].count_ones()<=3 && lows[orig].count_ones()<=3);
    }
    let mut seen=0usize;
    let mut found=false;
    for &(x,y) in g {
        let pair=(1<<x)|(1<<y);
        if seen&pair==0 && highs[x].count_ones()==3{
            assert_eq!(highs[x],highs[y]);
            found=true;
            if lows.iter().any(|&p|p.count_ones()==3 && p&highs[x]==0) {return true}
        }
        seen|=pair;
    }
    assert!(!found,"fresh three-contact high but no disjoint low: {g:?}");
    false
}

struct Dataset<const B:usize>{
    four:(Rows<B>,[u64;B]),
    five:(Rows<B>,[u64;B]),
}
impl<const B:usize> Dataset<B>{
    fn new(n:usize)->Self{ Self{four:seed(n,4),five:seed(n,5)} }
}

fn lifts<const B:usize>(g:&[(usize,usize)],n:usize,d:&Dataset<B>,mut child:impl FnMut(&[(usize,usize)])){
    let out=selected(g,n,&d.five);
    let mut e=[Edge::<B>::EMPTY;S];
    let mut live=[0usize;W];
    let mut range=n;
    let mut r=d.four.0;
    for i in 0..n{
        e[i]=Edge::probe(i,0,&r,g,n,out,d.four.1);
        live[i]=i;
    }
    for (j,&(a,b)) in g.iter().enumerate(){
        let prereq=(1u32<<j)|e[live[a]].before|e[live[b]].before;
        e[live[a]].after=1<<j;
        e[live[b]].after=1<<j;
        ce(&mut r,(a,b));
        for w in [a,b]{
            e[range]=Edge::probe(w,prereq,&r,&g[j+1..],n,out,d.four.1);
            live[w]=range;
            range+=1;
        }
    }
    let edges=&e[..range];
    let mut opts=[0u128;S];
    // j can follow i iff producing i does not consume j. This is a
    // pairwise relation because insertion imposes a total order.
    for (i,x) in edges.iter().enumerate(){
        let mut allowed=0u128;
        for (j,y) in edges.iter().enumerate(){
            if (x.before & y.after)==0 {allowed|=1u128<<j;}
        }
        opts[i]=allowed ^ (1u128<<i);
    }
    for (i,x) in edges.iter().enumerate(){
        if x.bad!=[0;B]{continue}
        let mut second=opts[i];
        'two:while second!=0{
            let j=second.trailing_zeros() as usize;second&=second-1;
            let y=&e[j];
            let mut rem=[0;B];
            let mut union=0;
            for t in 0..B{
                if (x.pass[t]&y.bad[t])!=0 {continue 'two;}
                rem[t]=x.pass[t]&y.pass[t];
                union|=rem[t];
            }
            assert_ne!(union,0,"selector with <3 inserted gates");
            let mut third=opts[i]&opts[j];
            'three:while third!=0{
                let k=third.trailing_zeros() as usize;third&=third-1;
                let z=&e[k];
                for t in 0..B{
                    if (rem[t]&(z.pass[t]|z.bad[t]))!=0 {continue 'three;}
                }
                // Explicitly construct the child and verify its entire target slice.
                let mut result:Gates=[(0,0);G];
                let mut pos=0;
                let mut left=(1u32<<g.len())-1;
                for p in [x,y,z]{
                    let mut take=p.before&left;
                    left^=take;
                    while take!=0{
                        result[pos]=g[take.trailing_zeros() as usize];
                        pos+=1;
                        take&=take-1;
                    }
                    assert_eq!(p.after&left,p.after);
                    result[pos]=(n,p.wire);
                    pos+=1;
                }
                while left!=0{
                    result[pos]=g[left.trailing_zeros() as usize];pos+=1;left&=left-1;
                }
                assert_eq!(pos,g.len()+3);
                child(&result[..pos]);
            }
        }
    }
}

fn read(path:&Path,name:&str,n:usize,mut test:impl FnMut(&[(usize,usize)])){
    let mut line=String::new();
    let mut f=BufReader::new(File::open(path.join(format!("{name}.txt"))).unwrap());
    loop{
        line.clear();if f.read_line(&mut line).unwrap()==0 {break;}
        let mut g:Gates=[(0,0);G];
        let mut pos=0;
        for tok in line.split_ascii_whitespace().skip(1){
            let (a,b)=tok.split_once(':').unwrap();
            let x:usize=a.parse().unwrap();
            let y:usize=b.parse().unwrap();
            assert!(x<n&&y<n&&x!=y);
            g[pos]=(x,y);
            pos+=1;
        }
        assert_eq!(pos,3*n-10);
        test(&g[..pos]);
    }
}
fn main(){
    let root=std::env::args().nth(1).unwrap();
    let path=Path::new(&root);
    let now=Instant::now();
    let d9=Dataset::<2>::new(9);
    let d10=Dataset::<4>::new(10);
    let d11=Dataset::<8>::new(11);
    let d12=Dataset::<13>::new(12);
    let d13=Dataset::<21>::new(13);
    let mut tally=[0u64;3];
    for name in ["a9m4","a9m1","a9m3","a9m2"]{
        let mut counts=[0u64;3];
        read(path,name,9,|g|{
            counts[0]+=1;
            lifts(g,9,&d9,|h|{
                counts[1]+=1;
                selected(h,10,&d10.five);
                counts[2]+=alternative(h) as u64;
            });
        });
        println!("{name} inputs/lifts/fresh-disjoint {counts:?} elapsed {:?}",now.elapsed());
        for j in 0..3{tally[j]+=counts[j];}
    }
    println!("all a9 inputs/lifts/fresh-disjoint {tally:?}");
    for (n,name) in [(10,"n10m4"),(10,"n10m5"),(11,"n11m4"),(12,"raw5"),(12,"raw6"),(10,"a10m1"),(10,"a10m2"),(10,"a10m3"),(10,"a10m4"),(10,"a10m5")]{
        let mut counts=[0u64;4];
        read(path,name,n,|g|{
            let mut from13=|k:&[(usize,usize)]|{
                counts[3]+=1;
                lifts(k,13,&d13,|f|panic!("unexpected n=14 {f:?}"));
            };
            let mut t12=0u64;
            let mut from12=|j:&[(usize,usize)]|{
                t12+=1;
                lifts(j,12,&d12,&mut from13);
            };
            let mut t11=0u64;
            let mut from11=|i:&[(usize,usize)]|{
                t11+=1;
                lifts(i,11,&d11,&mut from12);
            };
            if n==10{
                lifts(g,10,&d10,&mut from11);
                counts[0]+=1;
            }else if n==11{from11(g);}else{from12(g);}
            counts[1]+=t11;
            counts[2]+=t12;
        });
        println!("{name} occurrences n=10..13 {counts:?} elapsed {:?}",now.elapsed());
    }
    println!("PASS");
}
