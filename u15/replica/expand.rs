//! Expand compressed witness lists. The verifier separately proves coverage
//! by matching the serial counts. This decompressor is outside that proof.
use std::{io::{BufWriter,Write},fs::File};
type Labels=[usize;12];
type Gate=(usize,usize);
struct Arc{input:Gate, permutation:Labels, dst:usize}
struct Graph{n:usize,m:usize,edges:Vec<Vec<Arc>>}
impl Graph{
    fn write(&self, out:&mut BufWriter<File>, state:usize, names:Labels, mut path:Vec<Gate>, pairs:usize, raw:usize){
        if state==0{return}
        if state==1{
            assert_eq!(path.len(),self.n*3-10);
            write!(out,"m{}",self.m).unwrap();
            for &(i,j) in &path{write!(out," {i}:{j}").unwrap()}
            writeln!(out).unwrap();return
        }
        'arc:for e in &self.edges[state]{
            let (u,v)=e.input;
            let (i,j)=(names[u].min(names[v]),names[u].max(names[v]));
            let (mut p,mut r)=(pairs,raw);
            for x in [i,j]{
                if x<2*self.m{
                    if x/2>p{continue 'arc}p+=usize::from(x/2==p);
                }else{
                    if x>r{continue 'arc}r+=usize::from(x==r);
                }
            }
            for &(a,b) in path[self.m..].iter().rev(){
                if i==a || i==b || j==a || j==b{break}
                if (a,b)>(i,j){continue 'arc}
            }
            let mut next=[0;12];
            for h in 0..self.n{next[e.permutation[h]]=names[h]}
            next[e.permutation[u]]=i;next[e.permutation[v]]=j;
            path.push((i,j));self.write(out,e.dst,next,path.clone(),p,r);path.pop();
        }
    }
}
fn main(){
    let a=std::env::args().collect::<Vec<_>>();
    let data=std::fs::read_to_string(&a[1]).unwrap();
    let mut ints=data.split_ascii_whitespace().map(|s|s.parse::<usize>().unwrap());
    let (n,m,root)=(ints.next().unwrap(),ints.next().unwrap(),ints.next().unwrap());
    assert!(n<=12 && m*2<=n);
    let mut names=[0;12];for i in 0..n{names[ints.next().unwrap()]=i;}
    let mut g=Graph{n,m,edges:(0..=root).map(|_|Vec::new()).collect()};
    while let Some(id)=ints.next(){
        let input=(ints.next().unwrap(),ints.next().unwrap());let dst=ints.next().unwrap();
        assert!(id>dst);
        let mut permutation=[0;12];for x in &mut permutation[..n]{*x=ints.next().unwrap()}
        g.edges[id].push(Arc{input,dst,permutation});
    }
    let mut out=BufWriter::new(File::create(&a[2]).unwrap());
    g.write(&mut out,root,names,(0..m).map(|i|(2*i,2*i+1)).collect(),0,2*m);
    out.flush().unwrap();
}
