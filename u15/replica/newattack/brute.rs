// Append this harness to a local, instrumented copy of newenum/alt.rs via brute.py.
// Direct checks allow repeated segments, probe every possible triple, and perform
// no sensitivity tests, row-mode pruning, or path pruning.
fn brute(w:usize,parent:&[Gate])->Vec<(usize,usize,usize)>{
    let e=w+2*parent.len();
    let mut columns=Vec::new();
    let mut rows=(0usize..(1<<(w+1))).filter(|x|x.count_ones()==5).collect::<Vec<_>>();
    rows.sort_unstable_by_key(|v|((*v>>w&1)!=0)==(w==8));
    for chunk in rows.chunks(64){
        let mut src=[0u64;85];
        for (j,&mask) in chunk.iter().enumerate(){
            for t in 0..w {src[t]|=(((mask>>t)&1)as u64)<<j;}
            src[e]|=(((mask>>w)&1)as u64)<<j;
        }
        columns.push(src);
    }
    let mut ans=Vec::new();let mut feasible=0;
    for i in 0..e{
     for j in 0..e{
      'last:for k in 0..e{
        let mut triple=[i,j,k];
        // High-insertion routine in the dual numbers the old exits in reverse.
        if w==8{for a in &mut triple{if *a>=8{*a^=1;}}}
        // Resolve multiple cuts on an edge in the order they occur on the new input.
        let mut rename:[usize;78]=std::array::from_fn(|a|a);
        let mut args=[(0usize,0usize,0usize);35];
        for (p,edge) in triple.into_iter().enumerate(){
            let loc=e+2*p;
            let old=rename[edge];
            if w==8{
                args[p]=(old,loc,loc+1);
                rename[edge]=loc+1;
            }else{
                args[p]=(loc,old,loc+1);
                rename[edge]=loc+2;
            }
            // loc for the next tap is the preceding low in low-insertion mode.
            if p!=0 && w!=8{args[p].0-=1;}
        }
        let mut tip:[usize;14]=std::array::from_fn(|a|a);
        for (p,&(a,b)) in parent.iter().enumerate(){
            let (x,y)=(a as usize,b as usize);
            let dst=w+2*p;
            args[3+p]=(rename[tip[x]],rename[tip[y]],dst);
            tip[x]=dst;
            tip[y]=dst+1;
        }
        let len=parent.len()+3;
        let mut finished=0u64;
        let mut made=(1u128<<w)-1 | 1u128<<e;
        let mut order=[(0usize,0usize,0usize);35];let mut ptr=0usize;
        while ptr<len{
            let count=ptr;
            for g in 0..len{
                let (a,b,out)=args[g];
                if finished>>g&1==0 && made>>a&1==1 && made>>b&1==1{
                    finished|=1<<g;made|=3<<out;
                    order[ptr]=args[g];ptr+=1;
                }
            }
            if ptr==count{continue 'last;}
        }
        feasible+=1;
        for base in &columns{
            let mut r=*base;
            for &(a,b,x) in &order[..len]{r[x]=r[a]&r[b];r[x+1]=r[a]|r[b];}
            if w>8 && r[e+5]!=0 {continue 'last;}
            for t in 0..w{
                if !(4..9).contains(&t) && r[rename[tip[t]]]!=0{continue 'last;}
            }
        }
        ans.push((i,j,k));
      }
     }
    }
    println!("n={w} triples={} schedulable={} successes={}",e*e*e,feasible,ans.len());
    ans
}
fn main(){
    let s=Search::new(0);
    let input=std::fs::read_to_string("controls.txt").unwrap();
    for line in input.lines(){
        let mut split=line.split_ascii_whitespace();
        let n:usize=split.next().unwrap().parse().unwrap();
        let g=split.map(|pair|{let (a,b)=pair.split_once(':').unwrap();(a.parse::<u8>().unwrap(),b.parse::<u8>().unwrap())}).collect::<Vec<_>>();
        assert_eq!(g.len(),3*n-10);
        let mut cnt=[[0;3];16];
        match n{
            8=>extend(&s,&g,n,&s.init.0,&mut cnt),
            9=>extend(&s,&g,n,&s.init.1,&mut cnt),
            10=>extend(&s,&g,n,&s.init.2,&mut cnt),
            11=>extend(&s,&g,n,&s.init.3,&mut cnt),
            12=>extend(&s,&g,n,&s.init.4,&mut cnt),
            13=>extend(&s,&g,n,&s.init.5,&mut cnt),
            14=>extend(&s,&g,n,&s.init.6,&mut cnt),
            _=>unreachable!()
        }
        let mut calc=CALLS.lock().unwrap();
        calc.sort_unstable();
        let mut refset=brute(n,&g);
        if n==8{
            refset.retain(|&(a,_,_)|a<8);
            println!("fresh high insertions {}",refset.len());
        }
        assert_eq!(refset.as_slice(),calc.as_slice());
        if n<=13{assert!(!refset.is_empty());}
        calc.clear();
    }
    println!("PASS");
}
