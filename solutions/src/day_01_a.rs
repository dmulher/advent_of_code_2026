use std::collections::HashMap;

extern crate test;

// I tried to calculate the top 3 at the same time as the fold
// but this brought the bench up from 36,000ns to 44,500ns.
// I am sure there is a smarter way of doing it than this, but
// this is all I got for tonight.
// Current bench: ~30,200-30,800

pub fn main(contents: String) -> u64 {
  get_ids(contents)
}

fn get_ids(contents: String) -> u64 {
  let top_3 = contents
    .lines()
    .map(str_to_id)
    .fold(HashMap::new(), count_ids)
    .into_iter()
    .fold([(0u16, 0u8), (0u16, 0u8), (0u16, 0u8)], get_highest_3);
  (top_3[0].0 as u64) * (top_3[1].0 as u64) * (top_3[2].0 as u64)
}

fn str_to_id(line: &str) -> u16 {
  line.parse::<u16>().unwrap_or(0u16)
}

fn count_ids(mut track: HashMap<u16, u8>, id: u16) -> HashMap<u16, u8> {
  // Massive performance loss if we do this without mutation (>80,000ns)
  track.entry(id).and_modify(|val| *val += 1).or_insert(1);
  track
}

// Minor performance drop to do this without mutation
fn get_highest_3(highest_3: [(u16, u8); 3], next_val: (u16, u8)) -> [(u16, u8); 3] {
  if next_val.1 > highest_3[0].1 {
    [next_val, highest_3[0], highest_3[1]]
  } else if next_val.1 > highest_3[1].1 {
    [highest_3[0], next_val, highest_3[1]]
  } else if next_val.1 > highest_3[2].1 {
    [highest_3[0], highest_3[1], next_val]
  } else {
    highest_3
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 1;
  const PART: utils::Part = utils::Part::A;

  #[test]
  fn test_day_01_a() {
    const EXAMPLE_ANSWER: Option<u64> = Some(186276);
    const ANSWER: Option<u64> = Some(228101132);
    match utils::run_method::<u64>(&main, DAY, PART, (EXAMPLE_ANSWER, ANSWER)) {
      Err(message) => panic!("{}", message),
      Ok(val) if ANSWER.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  #[bench]
  fn bench_day_01_a(b: &mut Bencher) {
    let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
    b.iter(|| main(input.clone()));
  }
}
