extern crate test;

// Current bench: ~2,700ns

pub fn main(contents: String) -> u64 {
  get_ids(contents)
}

fn get_ids(contents: String) -> u64 {
  let id_counts = count_ids(contents);
  let top_3 = id_counts
    .into_iter()
    .enumerate()
    .fold([(0u16, 0u8), (0u16, 0u8), (0u16, 0u8)], get_highest_3);
  (top_3[0].0 as u64) * (top_3[1].0 as u64) * (top_3[2].0 as u64)
}

fn count_ids(contents: String) -> [u8; 999] {
  let mut id_counts = [0u8; 999];
  let mut id: usize = 0usize;
  contents
    .as_bytes()
    .into_iter()
    .for_each(|b| {
      if *b == b'\n' {
        id_counts[id as usize] += 1;
        id = 0usize;
      } else {
        id = id*10 + (b - b'0') as usize;
      }
    });
  if id != 0usize { id_counts[id] += 1; };
  id_counts
}

fn get_highest_3(highest_3: [(u16, u8); 3], next_val: (usize, u8)) -> [(u16, u8); 3] {
  if next_val.1 == 0 {
    highest_3
  } else if next_val.1 > highest_3[0].1 {
    [(next_val.0 as u16, next_val.1), highest_3[0], highest_3[1]]
  } else if next_val.1 > highest_3[1].1 {
    [highest_3[0], (next_val.0 as u16, next_val.1), highest_3[1]]
  } else if next_val.1 > highest_3[2].1 {
    [highest_3[0], highest_3[1], (next_val.0 as u16, next_val.1)]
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
