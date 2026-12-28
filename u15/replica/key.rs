// Lossless code for a comparator graph. Ties in sorting are deliberately arbitrary.
// Each gate uses one nibble. Low two bits for low exit, next two for high.
// 1 = terminal, 2 = previously unseen successor, 3 = repeat, 0 = padding.
// Last two words store a 5-bit target number for each repeat in encounter order.
#[inline]
pub fn key(gates:&[(u8,u8)]) -> [u64;4] {
    let k=gates.len();
    assert!((14..=32).contains(&k));
    let mut after=[32u8;16];
    let mut next=[[0u8;2];32];
    let mut shape=[0u32;33];
    let mut starts=u32::MAX>>(32-k);
    for (i,&(l,h)) in gates.iter().enumerate().rev(){
        let (a,b)=(after[l as usize],after[h as usize]);
        next[i]=[a,b];
        starts &= !((1u64<<a | 1u64<<b) as u32);
        shape[i]=(shape[a as usize].rotate_left(13)^shape[b as usize]).wrapping_add(0x6ac524ef).wrapping_mul(0x93bd3745);
        after[l as usize]=i as u8;after[h as usize]=i as u8;
    }
    let mut list=[0u8;32];let mut len=0usize;
    while starts!=0 {
        let x=starts.trailing_zeros() as u8; starts &= starts-1;
        let mut pos=len;
        while pos>0 && shape[list[pos-1] as usize]>shape[x as usize] {list[pos]=list[pos-1];pos-=1;}
        list[pos]=x;len+=1;
    }
    let mut assigned=[255u8;32];
    let mut code=0u128;let mut dest=0u128;let mut shift=0;
    for i in 0..k {
        let mut nibble=0u8;
        for (side,x) in next[list[i] as usize].into_iter().enumerate(){
            let kind=if x==32 {1} else {
                let id=&mut assigned[x as usize];
                if *id==255 {
                    *id=len as u8;list[len]=x;len+=1;2
                } else {dest|=(*id as u128)<<shift;shift+=5;3}
            };
            nibble|=kind<<(side*2);
        }
        code|=(nibble as u128)<<(4*i);
    }
    assert!(len==k && shift<=125);
    [code as u64,(code>>64)as u64,dest as u64,(dest>>64)as u64]
}
