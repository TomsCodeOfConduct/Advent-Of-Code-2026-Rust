// Rust 1.93
use std::io;

fn main() {
  let colours = ['r','o','y','g','b','v'];
  let mut input = String::new();

  io::stdin().read_line(&mut input).unwrap();

  //.trim() removes whitespace and newlines
  for instruction in input.trim().chars() {
    println!("{}", instruction);
  }
}
