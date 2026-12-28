//! Third independent 8->9 check, direct forced-zero propagation then explicit port splicing.
//! rustc --edition=2021 -Copt-level=3 -Ctarget-cpu=native fresh.rs && ./fresh.exe
use std::fs::File;
use std::io::{BufWriter,Write};
type Gate=(usize,usize);
fn seed(n:usize)->[u128;9]{
    let mut data=[0;9];
    let mut i=0;
    for row in 0usize..1<<n{
        if row.count_ones()==5{
            for j in 0..n{if row>>j&1!=0{data[j]|=1u128<<i;}}
            i+=1;
        }
    }
    assert_eq!(i,if n==9{126}else{56});
    data
}
#[inline(always)]
fn force(mut b:[u64;8],g:&[Gate],j:usize)->u64{
    let old=b[j];
    b[j]=0;
    for &(a,d) in g{
        let both=b[a]&b[d];b[d]|=b[a];b[a]=both;
    }
    old&!(b[0]|b[1]|b[2]|b[3])
}

// Segments 0..7 are raw. Each old comparator j produces 8+2j and 9+2j.
// Segment 36 is the ninth input. Taps j=14..16 produce 37..42.
const NO:usize=17;
#[derive(Clone,Copy)]
struct Net {
    adj:[usize;43], // consumer
    indeg:[u8;17],
    args:[(usize,usize);17],
    terminal:[usize;8],
    raw:[u128;43]
}
impl Net{
    #[inline(always)]
    fn check(&self,tri:[usize;3])->Option<bool>{
        let mut s=*self;
        // Interpose each tap independently. The old edge drives the tap,
        // and its previous consumer now reads the low exit of this tap.
        for p in 0..3{
            let edge=tri[p];let tap=14+p;
            let prior=s.adj[edge];
            s.adj[edge]=tap;
            let low=37+2*p;
            s.adj[low]=prior;
            if prior!=NO{
                let args=&mut s.args[prior];
                if args.0==edge{args.0=low;}else{assert_eq!(args.1,edge);args.1=low;}
                s.indeg[prior]+=u8::from(edge<8);
            }else{
                let w=s.terminal.iter().position(|&v|v==edge).unwrap();
                s.terminal[w]=low;
            }
            s.indeg[tap]=u8::from(edge>=8)+u8::from(p!=0);
            s.args[tap]=(edge,low-1);
            if p<2{s.adj[low+1]=tap+1;}
        }
        let mut queue=[0usize;17];
        let mut length=0usize;
        for i in 0..17{if s.indeg[i]==0{queue[length]=i;length+=1;}}
        let sources=length;
        let mut q=0;
        while q<length{
            let g=queue[q];
            q+=1;
            let (a,b)=s.args[g];
            let low=8+2*g+usize::from(g>=14);
            s.raw[low]=s.raw[a]&s.raw[b];
            s.raw[low+1]=s.raw[a]|s.raw[b];
            for e in [low,low+1]{
                let k=s.adj[e];
                if k==NO{continue;}
                assert_ne!(s.indeg[k],0);
                s.indeg[k]-=1;
                if s.indeg[k]==0{queue[length]=k;length+=1;}
            }
        }
        if length!=17{return None;} // cycle
        let all=(1u128<<126)-1;
        for j in 0..8{assert_eq!(s.raw[s.terminal[j]],if j<4{0}else{all});}
        assert_eq!(s.raw[42],all);
        let mut value=[0u64;18];let mut depth=[0u8;18];
        for &g in queue.iter().rev(){
            let low=8+2*g+usize::from(g>=14);
            let (l,h)=(s.adj[low],s.adj[low+1]);
            let p=value[l];
            value[g]=((p<<19|p>>45)^value[h]).wrapping_mul(0x72f8a513a5e569ef).wrapping_add(0x36ffa93586a90df7);
            depth[g]=depth[h]+1;
        }
        assert_eq!(depth[14],3);
        Some(queue[..sources].iter().all(|&g|depth[g]!=3||value[g]>=value[14]))
    }
}
fn verify(g:&[Gate],start:[u64;8],truth:[u128;9])->(usize,usize){
    let mut n=Net{adj:[NO;43],indeg:[0;17],args:[(0,0);17],terminal:[0;8],raw:[0;43]};
    let mut bits=[0u64;36];let mut ok=[0u64;36];
    n.raw[36]=truth[8];n.raw[..8].copy_from_slice(&truth[..8]);
    let mut r=start;
    for i in 0..8{
        n.terminal[i]=i;
        bits[i]=r[i];ok[i]=force(r,g,i);
    }
    for (j,&(x,y)) in g.iter().enumerate(){
        let (a,b)=(n.terminal[x],n.terminal[y]);
        n.adj[a]=j;n.adj[b]=j;
        n.args[j]=(a,b);n.indeg[j]=u8::from(a>=8)+u8::from(b>=8);
        let m=r[x]&r[y];r[y]|=r[x];r[x]=m;
        for (k,w) in [x,y].into_iter().enumerate(){
            let edge=8+j*2+k;
            n.terminal[w]=edge;bits[edge]=r[w];ok[edge]=force(r,&g[j+1..],w);
        }
    }
    let mut seen=0usize;let mut chosen=0usize;
    let all=(1u64<<56)-1;
    for i in 0..8{
        if bits[i]!=ok[i]{continue;}
        let todo=all^bits[i];
        for j in 0..36{
            if j==i || todo&(bits[j]^ok[j])!=0{continue;}
            let last=todo&!bits[j];
            assert_ne!(last,0);
            for k in 0..36{
                if k==i||k==j||last&!ok[k]!=0{continue;}
                if let Some(b)=n.check([i,j,k]){seen+=1;chosen+=usize::from(b);}
            }
        }
    }
    (seen,chosen)
}
fn main(){
    let now=std::time::Instant::now();
    let data=std::fs::read("../../shared/lead/index.bin").unwrap();
    let a=seed(8);let seed8=std::array::from_fn(|i|a[i]as u64);
    let seed9=seed(9);
    let mut output=BufWriter::new(File::create("fresh.tsv").unwrap());
    let mut total=[0u64;3];
    assert_eq!(data.len(),44*1333686);
    for (idx,block) in data.chunks(44*64).enumerate(){
        let (mut x,mut y)=(0usize,0usize);
        for rec in block.chunks_exact(44){
            let mut g=[(0,0);14];
            for (i,&v) in rec[2..16].iter().enumerate(){g[i]=((v/8)as usize,(v%8)as usize);}
            let (p,q)=verify(&g,seed8,seed9);
            x+=p;y+=q;
        }
        total[0]+=(block.len()/44)as u64;total[1]+=x as u64;total[2]+=y as u64;
        writeln!(output,"{}\t{}\t{x}\t{y}",idx*64+1,total[0]).unwrap();
        if idx%500==0{println!("progress {:?} {:?}",total,now.elapsed());}
    }
    output.flush().unwrap();
    println!("complete {:?} {:?}",total,now.elapsed());
}
