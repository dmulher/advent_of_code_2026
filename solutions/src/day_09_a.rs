extern crate test;

const UP_OBSTRUCTIONS: [u8; 4] = [b'#', b'J', b'L', b'-'];
const DOWN_OBSTRUCTIONS: [u8; 4] = [b'#', b'7', b'F', b'-'];
const LEFT_OBSTRUCTIONS: [u8; 4] = [b'#', b'J', b'7', b'|'];
const RIGHT_OBSTRUCTIONS: [u8; 4] = [b'#', b'L', b'F', b'|'];
const UP_CONNECTIONS: [u8; 3] = [b'F', b'7', b'|'];
const DOWN_CONNECTIONS: [u8; 3] = [b'L', b'J', b'|'];
const LEFT_CONNECTIONS: [u8; 3] = [b'F', b'L', b'-'];
const RIGHT_CONNECTIONS: [u8; 3] = [b'7', b'J', b'-'];

pub fn main(contents: String) -> u64 {
  print_cost(contents)
}

fn print_cost(contents: String) -> u64 {
  let mut cloned = contents.clone();
  let input = unsafe { cloned.as_bytes_mut() };
  let width = input.iter().position(|&c| c == b'\n').unwrap() + 1;
  let height = input.len() / width;
  for idx in 0..input.len() {
    update_pipe(input, idx, width, height, idx);
  }
  input.split(|&c| c == b'\n').map(|line| line.into_iter().map(|c| char::from(*c)).collect::<String>()).filter(|s| s != "").for_each(|line| println!("{:?}", line));
  input
    .into_iter()
    .map(|c| match c {
      b'|' => 2u64,
      b'-' => 3u64,
      b'F' => 5u64,
      b'7' => 7u64,
      b'L' => 11u64,
      b'J' => 13u64,
      _ => 0u64
    })
    .enumerate()
    .map(|(idx, v)| {
      v * (1 + (idx / width) + (idx % width) * 1000) as u64
    })
    .sum::<u64>()
}

fn update_pipe(pipes: &mut [u8], idx: usize, width: usize, height: usize, origin_idx: usize) -> () {
  let c = pipes[idx];
  if c != b'.' {
    return;
  }
  let obstruction_top = idx < width || UP_OBSTRUCTIONS.contains(&pipes[idx - width]);
  let obstruction_bot = idx >= (height - 1) * width || DOWN_OBSTRUCTIONS.contains(&pipes[idx + width]);
  let obstruction_left = idx % width == 0 || LEFT_OBSTRUCTIONS.contains(&pipes[idx - 1]);
  let obstruction_right = idx % width == width - 2 || RIGHT_OBSTRUCTIONS.contains(&pipes[idx + 1]);
  let connection_top = idx > width && UP_CONNECTIONS.contains(&pipes[idx - width]);
  let connection_bot = idx < (height - 1) * width && DOWN_CONNECTIONS.contains(&pipes[idx + width]);
  let connection_left = idx % width > 0 && LEFT_CONNECTIONS.contains(&pipes[idx - 1]);
  let connection_right = idx % width < width - 2 && RIGHT_CONNECTIONS.contains(&pipes[idx + 1]);
  let new_thing = match ((obstruction_top, obstruction_bot, obstruction_left, obstruction_right), (connection_top, connection_bot, connection_left, connection_right)) {
    ((true, true, false, false), _) | (_, (false, false, true, true)) => b'-',
    ((false, false, true, true), _) | (_, (true, true, false, false)) => b'|',
    ((true, false, true, false), _) | (_, (false, true, false, true)) => b'F',
    ((true, false, false, true), _) | (_, (false, true, true, false)) => b'7',
    ((false, true, true, false), _) | (_, (true, false, false, true)) => b'L',
    ((false, true, false, true), _) | (_, (true, false, true, false)) => b'J',
    _ => c,
  };
  pipes[idx] = new_thing;
  if new_thing != c {
    if !obstruction_top {
      update_pipe(pipes, idx - width, width, height, origin_idx);
    }
    if !obstruction_bot && origin_idx > idx + width {
      update_pipe(pipes, idx + width, width, height, origin_idx);
    }
    if !obstruction_left {
      update_pipe(pipes, idx - 1, width, height, origin_idx);
    }
    if !obstruction_right && origin_idx > idx + 1 {
      update_pipe(pipes, idx + 1, width, height, origin_idx);
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 9;
  const PART: utils::Part = utils::Part::A;

  #[test]
  fn test_day_09_a() {
    const EXAMPLE_ANSWER: Option<u64> = Some(1853455);
    const ANSWER: Option<u64> = Some(8023509727);
    match utils::run_method::<u64>(&main, DAY, PART, (EXAMPLE_ANSWER, ANSWER)) {
      Err(message) => panic!("{}", message),
      Ok(val) if ANSWER.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  // #[bench]
  // fn bench_day_09_a(b: &mut Bencher) {
  //   let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
  //   b.iter(|| main(input.clone()));
  // }
}
