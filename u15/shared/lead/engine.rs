#[allow(dead_code)]
mod b {
include!("../../cores/B/search.rs");
use std::io::BufRead;
fn quick<const L: usize>(
    g: &[G],
    n: usize,
    out: u16,
    high: bool,
    (init, all): &(Plane<L>, [u64; L]),
    mut emit: impl FnMut(Vec<G>) -> bool,
) -> bool {
    if cfg!(direct) {
        return replay(g, n, out, high, &(init.clone(), all.clone()), emit);
    }
    let mut v = *init;
    let mut seg = Vec::with_capacity(78);
    let mut last = [0u64; 14];
    for i in 0..=g.len() {
        let mut stamp = |a: usize| {
            let mut pass = v[a];
            if high {
                for z in 0..L {
                    pass[z] ^= all[z];
                }
            }
            seg.push(Seg {
                wire: a,
                req: last[a],
                end: 1u64 << i,
                pass,
                bad: [0; L],
            });
        };
        if i == g.len() {
            for a in 0..n {
                stamp(a);
            }
            break;
        }
        let (a, b) = g[i];
        stamp(a);
        stamp(b);
        let m = last[a] | last[b] | (1u64 << i);
        last[a] = m;
        last[b] = m;
        step(&mut v, g[i]);
    }
    // bad means changing this bit has its unique effect on the wrong final side
    let mut wrong = [[0u64; L]; 14];
    for a in 0..n {
        if (out >> a & 1 != 0) == high {
            wrong[a] = *all;
        }
        let e = &mut seg[2 * g.len() + a];
        for z in 0..L {
            e.bad[z] = wrong[a][z] & !e.pass[z];
        }
    }
    for (i, &(a, b)) in g.iter().enumerate().rev() {
        for z in 0..L {
            let x = seg[2 * i].pass[z];
            let y = seg[2 * i + 1].pass[z];
            let (u, w) = if high {
                (wrong[a][z], wrong[b][z])
            } else {
                (wrong[b][z], wrong[a][z])
            };
            wrong[a][z] = (!y & u) | (y & w);
            wrong[b][z] = (!x & u) | (x & w);
            seg[2 * i].bad[z] = !x & wrong[a][z];
            seg[2 * i + 1].bad[z] = !y & wrong[b][z];
        }
    }

    assert!(!high&&n>=9&&n<=14);
    // Exclude old segments on already saturated maximum routes.
    let mut active=[true;14];
    let mut length=[0;14];
    for &(a,b) in g.iter().rev(){
        length[b]+=1; length[a]=length[b];
    }
    for i in 0..n {active[i]=length[i]==3;}
    let mut allow=[true;80];
    for (j,&(a,b)) in g.iter().enumerate(){
       allow[2*j]=!active[a];allow[2*j+1]=!active[b];
       active[b]|=active[a];active[a]=false;
    }
    for j in 0..n {allow[2*g.len()+j]=!active[j];}
    let mut z=0;seg.retain(|e|{let ok=allow[z] && (0..L).any(|i|e.pass[i]|e.bad[i]!=all[i]);z+=1;ok});
    let mut bad=[[0u64;L];80];for(i,x)in seg.iter().enumerate(){for u in 0..L{bad[i][u]=x.pass[u]|x.bad[u];}}
    for (i,a) in seg.iter().enumerate(){
       if a.bad!=[0;L]{continue;}
       'mid:for(j,b)in seg.iter().enumerate(){
          if b.end&a.req!=0||i==j{continue;}
          let mut rem=[0u64;L];let mut nz=0;
          for r in 0..L{
             if a.pass[r]&b.bad[r]!=0{continue 'mid;}
             rem[r]=a.pass[r]&b.pass[r];if rem[r].count_ones()>rem[nz].count_ones(){nz=r;}
          }
          if rem[nz]==0{panic!("short lift");}
          let deps=a.req|b.req;
          for k in 0..seg.len(){
             if rem[nz]&bad[k][nz]!=0{continue;}
             if seg[k].end&deps==0 && (0..L).all(|u| rem[u]&bad[k][u]==0){
                if emit(make(g,n,&[*a,*b,seg[k]],high)){return true;}
             }
          }
       }
    }
    false
}

include!("../C/canonical.rs");
use super::succ::packed;
use std::sync::{Mutex,atomic::{AtomicUsize, Ordering::Relaxed}};
use std::io::{Read,BufWriter};
use std::fs::File;
type Key=[u64;4];
fn hash(k:Key)->u64{
 let mut h=0xc3a5c85c97cb3127u64;
 for v in k{h=(h^v).wrapping_mul(0x9e3779b185ebca87).rotate_left(25);}
 h^(h>>29)
}
struct CacheTable{p:Vec<Mutex<Vec<Key>>>,mask:usize}
impl CacheTable{
 fn new(bits:u32)->Self{assert!((10..=25).contains(&bits));Self{p:(0..1024).map(|_|Mutex::new(vec![[0;4];1<<(bits-10)])).collect(),mask:(1<<bits)-1}}
 fn access(&self,k:Key,put:bool)->bool{
    let at=hash(k)as usize&self.mask;
    let mut block=self.p[at&1023].lock().unwrap();
    let z=&mut block[at>>10];
    if *z==k{return true;}
    if put{*z=k;}
    false
 }
}
struct Work{
 h:(Plane<1>,[u64;1]),a:(Plane<2>,[u64;2]),b:(Plane<4>,[u64;4]),c:(Plane<6>,[u64;6]),d:(Plane<8>,[u64;8]),e:(Plane<12>,[u64;12]),f:(Plane<16>,[u64;16]),
 table:CacheTable, policy:usize, goal:usize, mode:usize, stop:std::time::Instant
}
#[derive(Default)]
struct RunStats{
 tried:[u64;16],accepted:[u64;16],hits:[u64;16],tested:[u64;16],writes:[u64;16]
}
fn visit(w:&Work,s:&mut RunStats,n:usize,g:Vec<G>,out:u16)->bool{
 s.tried[n]+=1;
 if w.policy==1 && !canonical(&g,n,n-1){return false;}
 s.accepted[n]+=1;
 if n==w.goal{
    check(&g,n,5,out);println!("WITNESS n={n} mask={out} {}",show(&g));
    return true;
 }
 let usecache=w.mode!=0 && n>=w.mode;
 let k=if usecache{packed(&g)}else{[0;4]};
 if usecache && w.table.access(k,false){s.hits[n]+=1;return false;}
 s.tested[n]+=1;
 let mut advance=|h:Vec<G>| visit(w,s,n+1,h,out);
 let solved=match n{
 9=>quick(&g,n,out,false,&w.a,&mut advance),
 10=>quick(&g,n,out,false,&w.b,&mut advance),
 11=>quick(&g,n,out,false,&w.c,&mut advance),
 12=>quick(&g,n,out,false,&w.d,&mut advance),
 13=>quick(&g,n,out,false,&w.e,&mut advance),
 14=>quick(&g,n,out,false,&w.f,&mut advance),
 _=>unreachable!()};
 if !solved && usecache{w.table.access(k,true);s.writes[n]+=1;}
 solved
}
pub fn run(){
 assert!(cfg!(all_paths)&&!cfg!(direct));
 let args=std::env::args().collect::<Vec<_>>();
 let file=&args[1];
 let a=args[2..].iter().map(|x|x.parse::<usize>().unwrap()).collect::<Vec<_>>();
 let threads=a[0];let policy=a[1];let goal=a[2];let mode=a[3];let bits=a[4];let secs=a[5];let sample=a[6];
 assert!(policy<=1&&(9..=15).contains(&goal)&&threads>=1&&sample<=bits);
 let start=std::time::Instant::now();
 let w=Work{h:binary(8,5),a:binary(9,4),b:binary(10,4),c:binary(11,4),d:binary(12,4),e:binary(13,4),f:binary(14,4),table:CacheTable::new(bits as u32),policy,goal,mode,stop:start+std::time::Duration::from_secs(secs as u64)};
 let input=std::fs::read(format!("{file}.in")).unwrap();
 assert_eq!(input.len()%18,0);
 let seed=std::fs::read(format!("{file}.seed")).unwrap();
 assert_eq!(seed.len()%32,0);
 for b in seed.chunks_exact(32){let k=std::array::from_fn(|i|u64::from_le_bytes(b[8*i..8*i+8].try_into().unwrap()));w.table.access(k,true);}
 let index=AtomicUsize::new(0);
 let mut t=RunStats::default();let mut ids=vec![];
 std::thread::scope(|scope|{
    let workers=(0..threads).map(|_|scope.spawn(||{
       let mut s=RunStats::default();let mut done=vec![];
       loop{
          if std::time::Instant::now()>=w.stop{break;}
          let i=index.fetch_add(1,Relaxed);
          if i>=input.len()/18{break;}
          let data=&input[18*i..18*i+18];let id=u32::from_le_bytes(data[..4].try_into().unwrap());
          let g=data[4..].iter().map(|&x|((x/8)as usize,(x%8)as usize)).collect::<Vec<_>>();
          let test=binary::<2>(8,4);assert_eq!(valid(&test.0,&test.1,8,&g),240);
          let yes=lifts(&g,8,240,true,&w.h,|h|{
             if h[0].1!=8{return false;}
             visit(&w,&mut s,9,h,496)
          });
          if yes{println!("success root {id}");std::process::exit(2);}
          done.push(id);
          if i%2000==0{println!("start-index {i} completed id {id} at {:?}",start.elapsed());}
       }
       (s,done)
    })).collect::<Vec<_>>();
    for j in workers{let (s,d)=j.join().unwrap();ids.extend(d);for n in 9..=15{
        t.tried[n]+=s.tried[n];t.accepted[n]+=s.accepted[n];t.hits[n]+=s.hits[n];t.tested[n]+=s.tested[n];t.writes[n]+=s.writes[n];
    }}
 });
 ids.sort_unstable();
 let mut done=BufWriter::new(File::create(format!("{file}.done")).unwrap());
 for id in &ids{done.write_all(&id.to_le_bytes()).unwrap();}done.flush().unwrap();
 let mut persist=BufWriter::new(File::create(format!("{file}.memo")).unwrap());let mut count=0;
 for b in &w.table.p{for &k in b.lock().unwrap().iter(){if k!=[0;4] && hash(k)>>1&((1<<sample)-1)==0{
   for x in k{persist.write_all(&x.to_le_bytes()).unwrap();}count+=1;
 }}}
 persist.flush().unwrap();
 for n in 9..=15{
   assert_eq!(t.accepted[n],t.hits[n]+t.tested[n]);if mode!=0&&n>=mode{assert_eq!(t.writes[n],t.tested[n]);}
   println!("n {n} trials {} kept {} hits {} tested {} writes {}",t.tried[n],t.accepted[n],t.hits[n],t.tested[n],t.writes[n]);
 }
 println!("FINISHED policy {policy} goal {goal} rows {} of {} loaded {} stored {count} time {:?}",ids.len(),input.len()/18,seed.len()/32,start.elapsed());
}
}
#[path="../A/succ.rs"] mod succ;
fn main(){b::run();}

