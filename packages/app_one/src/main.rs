use rand;
use shared_lib;

fn main() {
    let x: u8 = rand::random();
    let y: u8 = rand::random();
    println!("x: {}", x);
    println!("y: {}", y);
    println!("add: {}", shared_lib::add::<u8, u16>(x, y));
}
