extern crate test;

// Current bench: 740-780ns

pub fn main(contents: String) -> u16 {
  get_distance(contents)
}

fn get_distance(contents: String) -> u16 {
  let mut instructions = [0u16; 6];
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
    .for_each(|instruction| {
      instructions[instruction] += 1;
    });
  let mut val: u16 = instructions[0] * 6;
  let mut pos = 0;
  for i in (1..=5).rev() {
    if instructions[i] == 0 {
      continue;
    }
    if pos == 0 {
      val += (i as u16) + (instructions[i] - 1) * 6;
    } else {
      val += 6 - (pos - (i as u16)) + (instructions[i] - 1) * 6
    }
    pos = i as u16;
  }
  val
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 2;
  const PART: utils::Part = utils::Part::B;

  #[test]
  fn test_day_02_b() {
    const EXAMPLE_ANSWER: Option<u16> = Some(32);
    const ANSWER: Option<u16> = Some(6007);
    match utils::run_method::<u16>(&main, DAY, PART, (EXAMPLE_ANSWER, ANSWER)) {
      Err(message) => panic!("{}", message),
      Ok(val) if ANSWER.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  #[bench]
  fn bench_day_02_b(b: &mut Bencher) {
    let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
    b.iter(|| main(input.clone()));
  }
}
