use std::{cmp::Ordering, io};

use rand::Rng;

fn main() {
    use std::io;

fn main() {


    let arr = [1,2,3,4,5];

    println!("Enter your index");


    let mut input = String::new();

    io::stdin()
    .read_line(&mut input)
    .expect("Failed to read line");

    let index : usize = input
    .trim()
    .parse()
    .expect("Index entered was not a number");

    let elem = arr[index];

    println!("The value of the element at index {index}, value : {elem}");
}
}
