#[derive(Default,Debug)]
pub struct SquareBoolMatrix {
    data: Box<[u8]>,
    n:usize
}

impl SquareBoolMatrix{
    pub fn new(n:usize)->Self {
        let bit_count = n.checked_mul(n).expect("matrix dimensions overflow");
        unsafe{
            Self { data: Box::new_zeroed_slice((bit_count).div_ceil(8)).assume_init(), n }
        }
    }
    pub fn size(&self)->usize{
        self.n
    }
    pub unsafe fn get_unchecked(&self,i:usize,j:usize)->bool {
        let linear_index=i*self.n+j;
        let mask=1u8 << (linear_index%8);
        let byte=unsafe{self.data.get_unchecked(linear_index/8)};
        byte & mask != 0
    }

    pub fn get(&self,i:usize,j:usize)->Option<bool>{
        (i<self.n && j<self.n).then(|| {unsafe{self.get_unchecked(i, j)}}) 
    }

    pub unsafe fn set_unchecked(&mut self,i:usize,j:usize,value:bool)->() {
        let linear_index=i*self.n+j;
        let bit_selected=linear_index%8;
        let mask=1u8 << (bit_selected);
        let byte=unsafe{self.data.get_unchecked_mut(linear_index/8)};
        *byte= (*byte & !mask) | (u8::from(value) << bit_selected);

    }

    pub fn set(&mut self,i:usize,j:usize,value:bool)->Option<()>{
        (i<self.n && j<self.n).then(|| {unsafe{self.set_unchecked(i, j,value)}}) 
    }
}

pub fn pretty_print_qrcode(qrcode:&SquareBoolMatrix){
    const BLACK: &str = "\x1b[40m  ";
    const WHITE: &str = "\x1b[107m  ";
    for i in 0..qrcode.size(){
        for j in 0..qrcode.size(){
            let module = if qrcode.get(i, j).unwrap() { BLACK } else { WHITE };
            print!("{module}");
        }
        println!("\x1b[0m");
    }
}