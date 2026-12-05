extern crate test;

// Current bench: 136,500-142,500ns

pub fn main(contents: String) -> u16 {
  get_barcode_cost(contents)
}

fn get_barcode_cost(contents: String) -> u16 {
  let barcode: Vec<u8> = contents.chars().filter_map(colour_to_bin).collect();
  for i in 1..barcode.len() {
    let mut instruction = barcode[0..i].into_iter().map(|col| *col).clone().collect::<Vec<u8>>();
    let chunks = barcode.chunks(i).skip(1);
    let mut success = true;
    for chunk in chunks {
      for j in 0..chunk.len() {
        let comb = instruction[j] & chunk[j];
        if comb == 0 {
          success = false;
          break;
        } else {
          instruction[j] = comb;
        }
      }
      if !success {
        break;
      }
    }
    if success {
      return i as u16;
    }
  }
  0
}

fn colour_to_bin(c: char) -> Option<u8> {
  match c {
    'r' => Some(1),
    'o' => Some(2),
    'y' => Some(4),
    'g' => Some(8),
    'b' => Some(16),
    'v' => Some(32),
    '?' => Some(63),
    _ => None,
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 4;
  const PART: utils::Part = utils::Part::B;

  #[test]
  fn test_day_04_b() {
    const EXAMPLE_ANSWER: Option<u16> = Some(16);
    const ANSWER: Option<u16> = Some(1803);
    match utils::run_method::<u16>(&main, DAY, PART, (EXAMPLE_ANSWER, ANSWER)) {
      Err(message) => panic!("{}", message),
      Ok(val) if ANSWER.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  #[bench]
  fn bench_day_04_b(b: &mut Bencher) {
    let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
    b.iter(|| main(input.clone()));
  }
}
