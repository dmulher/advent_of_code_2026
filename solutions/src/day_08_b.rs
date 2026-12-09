use std::collections::HashMap;

extern crate test;

// Current bench: ~3,200-3,400ns

pub fn main(contents: String) -> String {
  get_password(contents)
}

fn get_password(contents: String) -> String {
  let mut lines = contents.lines();
  let seed = lines.next().unwrap().strip_prefix("Seed: ").unwrap();
  let password_start = lines.next().unwrap().strip_prefix("Password start: ").unwrap().parse::<usize>().unwrap() + 100000000000000;
  let password_length = lines.next().unwrap().strip_prefix("Password length: ").unwrap().parse::<usize>().unwrap();
  let total_length = password_start + password_length;
  let seed_length = seed.len();

  // At pos (seed_length - 1)+x
  // We first find the triangle root of x, (sqrt(8x+1)-1)/2
  // We take the ceiling of that, which is how many times we need to do this process
  // If we subtract the previous triangle number and add 1, we get it's position in that triangle number
  // So if we are getting 2, that is in the second triangle number, minus 1 + 1, it is the 0th position of that number
  // We can then get the previous position by 2(t-1) - p

  let chars: Vec<char> = seed.chars().collect();
  let mut memo: HashMap<usize, usize> = HashMap::new();
  let password: String = ((password_start-1)..(total_length-1))
    .map(|idx| chars[get_original_idx(idx, seed_length, &mut memo)])
    .collect();
  password
}

fn get_original_idx(idx: usize, seed_length: usize, memo: &mut HashMap<usize, usize>) -> usize {
  if let Some(ans) = memo.get(&idx) {
    *ans
  } else if idx < seed_length {
    idx
  } else {
    let append_idx = idx + 1 - seed_length;
    let root: f32 = ((8.*(append_idx as f32)+1.).sqrt()-1.) / 2.;
    let triangle_root = root.ceil() as u64;
    let previous_triangle = ((triangle_root - 1) * triangle_root) / 2;
    let iter_pos = append_idx + 1 - previous_triangle as usize;
    let original_idx = 2*triangle_root as usize - iter_pos;
    let ans = get_original_idx(original_idx, seed_length, memo);
    memo.insert(idx, ans);
    ans
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 8;
  const PART: utils::Part = utils::Part::B;

  #[test]
  fn test_day_08_b() {
    let example_answer: Option<String> = Some("edebcaac".to_string());
    let answer: Option<String> = Some("mqnfsdqpqnfsdhpm".to_string());
    match utils::run_method::<String>(&main, DAY, PART, (example_answer, answer.clone())) {
      Err(message) => panic!("{}", message),
      Ok(val) if answer.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  #[bench]
  fn bench_day_08_b(b: &mut Bencher) {
    let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
    b.iter(|| main(input.clone()));
  }
}
