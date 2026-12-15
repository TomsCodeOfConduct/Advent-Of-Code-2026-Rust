use std::io::{self, Read};
use std::collections::HashMap;

fn main() {
  let mut input = String::new();
  let mut freq_map = HashMap::new();

  io::stdin()
      .read_to_string(&mut input)
      .unwrap();
  
  for line in input.lines() {
    let id: i32 = line.trim().parse().unwrap();
    //C++ equivalent: freq_map[id]++ (inserts a 0 if ID not found)
    *freq_map.entry(id).or_insert(0) += 1;
  }
  println!("Found {} IDs", freq_map.len());

  for(id,count) in &freq_map {
    println!("ID {} appears {} times", id, count);
  }
  
  //==== Sort ID's into Vector ====
  let sorted_vector = sort_ids(&freq_map);

  //==== Multiply the top 3 most common ID values ====
  let total_highest: i64 = multiply_ids(&sorted_vector, true);
  //and least common
  let total_lowest: i64 = multiply_ids(&sorted_vector, false);
  
  println!("Highest total (Part 1): {}", total_highest);
  println!("Highest total (Part 2): {}", total_lowest);
  
}

fn multiply_ids(sorted_ids: &Vec<(&i32, &i32)>, find_highest: bool) -> i64 {
  let mut total: i64 = 1;

  if find_highest {
    for (id, _) in sorted_ids.iter().take(3) {
      total *= i64::from(**id);
    }
  }
  else{
    //.rev iterates backwards through vector
    for (id, _) in sorted_ids.iter().rev().take(3) {
      total *= i64::from(**id);
    }
  }

  return total;
  
}

fn sort_ids(unsorted_freqs: &HashMap<i32, i32>) -> Vec<(&i32, &i32)> {
  let mut sorted_vector: Vec<(&i32, &i32)> = unsorted_freqs.iter().collect();
  sorted_vector.sort_by(|a, b| {
    b.1.cmp(a.1).then_with(|| a.0.cmp(b.0))
  });

  for(id, count) in sorted_vector.iter().take(3) {
    println!("ID: {}, Count: {}", id, count);
  }

  return sorted_vector;
}
