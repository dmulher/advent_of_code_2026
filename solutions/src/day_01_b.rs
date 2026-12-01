use std::collections::HashMap;

extern crate test;

pub fn main(contents: String) -> u64 {
  get_ids(contents)
}

#[derive(Debug)]
struct Ids {
  id_map: HashMap<u16, u8>,
  first: u16,
  second: u16,
  third: u16
}

fn get_ids(contents: String) -> u64 {
  let id_map = contents
    .lines()
    .map(str_to_id)
    .fold(HashMap::new(), count_ids);
  let bottom_3 = id_map.iter().fold([(0u16, 0u8), (0u16, 0u8), (0u16, 0u8)], |mut acc, (id, val)| {
    if val < &acc[2].1 || acc[2].1 == 0 {
      acc[2] = (*id, *val);
    }
    if val < &acc[1].1 || acc[1].1 == 0 {
      acc[2] = acc[1];
      acc[1] = (*id, *val);
    }
    if val < &acc[0].1 || acc[0].1 == 0 {
      acc[1] = acc[0];
      acc[0] = (*id, *val);
    }
    acc
  });
  (bottom_3[0].0 as u64) * (bottom_3[1].0 as u64) * (bottom_3[2].0 as u64)
}

fn str_to_id(line: &str) -> u16 {
  line.parse::<u16>().unwrap_or(0u16)
}

fn count_ids(mut track: HashMap<u16, u8>, id: u16) -> HashMap<u16, u8> {
  track.entry(id).and_modify(|val| *val += 1).or_insert(1);
  track
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 1;
  const PART: utils::Part = utils::Part::B;

  #[test]
  fn test_day_01_b() {
    const EXAMPLE_ANSWER: Option<u64> = Some(193050);
    const ANSWER: Option<u64> = Some(82294380);
    match utils::run_method::<u64>(&main, DAY, PART, (EXAMPLE_ANSWER, ANSWER)) {
      Err(message) => panic!("{}", message),
      Ok(val) if ANSWER.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  #[bench]
  fn bench_day_01_b(b: &mut Bencher) {
    let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
    b.iter(|| main(input.clone()));
  }
}
