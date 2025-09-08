use rand;
use shared_lib;

fn main() {
    let a: u8 = rand::random();
    let b: u8 = rand::random();
    println!("a: {}", a);
    println!("b: {}", b);
    println!("add: {}", shared_lib::add::<u8, u16>(a, b));
}
