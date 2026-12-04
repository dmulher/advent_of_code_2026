extern crate test;

// Current bench: 56,000-60,000ns

pub fn main(contents: String) -> u32 {
  get_barcode_cost(contents)
}

fn get_barcode_cost(contents: String) -> u32 {
  contents
    .lines()
    .map(|line| {
      let line_len = line.len();
      let total_bits = line_len*6;
      let colour_line = line
        .chars()
        .map(colour_to_bin)
        .fold(0u64, |acc, col| (acc << 6) + col as u64);
      let mut i = 1;
      while i <= line_len {
        let instruction_length = i * 6;
        let mut instruction = colour_line >> (total_bits-instruction_length);
        let mut success = true;
        for j in 1..(line_len.div_ceil(i)) {
          let is_last = j == line_len.div_ceil(i) - 1;
          let extra_shift = is_last as usize * ((i - (line_len % i)) % i);
          instruction = instruction >> (extra_shift * 6);
          let bottom_chop = total_bits.saturating_sub(instruction_length*(j + 1));
          let chunk = (colour_line >> bottom_chop) % (1 << (instruction_length - extra_shift * 6));
          let new_instruction = instruction & chunk;
          for k in 0..(i - extra_shift) {
            let mask = 63 << (k * 6);
            if (mask & new_instruction) == 0 {
              success = false;
              break;
            }
          }
          if !success {
            break;
          }
          instruction = new_instruction
        }
        // println!("We are measuring success as {}", success);
        if success {
          break;
        }
        i += 1;
      }
      i
    })
    .sum::<usize>() as u32
}

fn colour_to_bin(c: char) -> u8 {
  match c {
    'r' => 1,
    'o' => 2,
    'y' => 4,
    'g' => 8,
    'b' => 16,
    'v' => 32,
    '?' => 63,
    _ => 0,
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 4;
  const PART: utils::Part = utils::Part::A;

  #[test]
  fn test_day_04_a() {
    const EXAMPLE_ANSWER: Option<u32> = Some(10);
    const ANSWER: Option<u32> = Some(7823);
    match utils::run_method::<u32>(&main, DAY, PART, (EXAMPLE_ANSWER, ANSWER)) {
      Err(message) => panic!("{}", message),
      Ok(val) if ANSWER.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  #[bench]
  fn bench_day_04_a(b: &mut Bencher) {
    let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
    b.iter(|| main(input.clone()));
  }
}
