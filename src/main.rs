// Github Repository: https://github.com/oyinade32/Wired-algorithm.git
use std::io::{self, Read};

fn main() {

    // Read the entire input 

    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut n: u64 = input.trim().parse().unwrap();

    // Print first number 
    
    print!("{}", n);

    while n != 1 {
        if n % 2 == 0 {
            n /= 2;
        } else {
            n = 3 * n + 1;
        }
        print!("{}", n);
    }

    println!();
}