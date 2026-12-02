extern crate test;

// Current bench: 900-960ns

pub fn main(contents: String) -> u16 {
  get_distance(contents)
}

fn get_distance(contents: String) -> u16 {
  contents
    .chars()
    .map(|c| match c {
      'r' => 0,
      'o' => 1,
      'y' => 2,
      'g' => 3,
      'b' => 4,
      'v' => 5,
      _ => 0,
    })
    .fold((0u8, 0u16), |acc, to| {
      if to < acc.0 {
        (to, acc.1 + (6 - (acc.0 - to) as u16))
      } else if to > acc.0 {
        (to, acc.1 + (to - acc.0) as u16)
      } else {
        (to, acc.1 + 6)
      }
    }).1
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 2;
  const PART: utils::Part = utils::Part::A;

  #[test]
  fn test_day_02_a() {
    const EXAMPLE_ANSWER: Option<u16> = Some(16);
    const ANSWER: Option<u16> = Some(3625);
    match utils::run_method::<u16>(&main, DAY, PART, (EXAMPLE_ANSWER, ANSWER)) {
      Err(message) => panic!("{}", message),
      Ok(val) if ANSWER.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  #[bench]
  fn bench_day_02_a(b: &mut Bencher) {
    let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
    b.iter(|| main(input.clone()));
  }
}
