use crate::binary_matrix::{SquareBoolMatrix, pretty_print_qrcode};

pub mod binary_matrix;

fn main() {
    let mut qrcode=SquareBoolMatrix::new(5);
    qrcode.set(3, 2, true);
    qrcode.set(2, 3, true);
    qrcode.set(2, 4, true);
    pretty_print_qrcode(&qrcode);
}
