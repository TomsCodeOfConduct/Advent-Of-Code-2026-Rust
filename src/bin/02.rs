// Rust 1.93
use std::io;

fn main() {
  let mut input = String::new();
  let colours = ['r,'o']

  io::stdin().read_line(&mut input).unwrap();

  //.trim() removes whitespace and newlines
  for instruction in input.trim().chars() {
    println!("{}", instruction);
  }
}
