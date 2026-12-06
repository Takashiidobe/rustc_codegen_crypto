mod annotations;

use annotations::{observe, secret};
use std::hint::black_box;

fn main() {
    let table = black_box([2u8, 3, 5, 7]);
    let mut index = black_box(2usize);
    secret(&mut index);
    let mut result = unsafe { table.as_ptr().add(index).read_volatile() };
    observe(&mut result);
}
