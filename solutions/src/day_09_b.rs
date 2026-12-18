extern crate test;

const UP_OBSTRUCTIONS: [u8; 4] = [b'#', b'J', b'L', b'-'];
const DOWN_OBSTRUCTIONS: [u8; 4] = [b'#', b'7', b'F', b'-'];
const LEFT_OBSTRUCTIONS: [u8; 4] = [b'#', b'J', b'7', b'|'];
const RIGHT_OBSTRUCTIONS: [u8; 4] = [b'#', b'L', b'F', b'|'];
const UP_CONNECTIONS: [u8; 3] = [b'F', b'7', b'|'];
const DOWN_CONNECTIONS: [u8; 3] = [b'L', b'J', b'|'];
const LEFT_CONNECTIONS: [u8; 3] = [b'F', b'L', b'-'];
const RIGHT_CONNECTIONS: [u8; 3] = [b'7', b'J', b'-'];

const PIPE: u8 = 1;
const HYPHEN: u8 = 2;
const F: u8 = 4;
const SEVEN: u8 = 8;
const L: u8 = 16;
const J: u8 = 32;

const SHAPES: [u8; 6] = [PIPE, HYPHEN, F, SEVEN, L, J];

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
  println!("------------------------GUARANTEED------------------------");
  input.split(|&c| c == b'\n').map(|line| line.into_iter().map(|c| char::from(*c)).collect::<String>()).filter(|s| s != "").for_each(|line| println!("{:?}", line));
  // Now that we have all the guaranteed pipes, we can look at the chunks of non-guaranteed pipes
  for idx in 0..input.len() {
    if input[idx] == b'.' {
      attempt_pipe(input, idx, width, height);
    }
  }

  println!("------------------------ATTEMPTED------------------------");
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
  let obstructions_and_connections = get_obstructions_and_connections(&pipes, idx, width, height);
  let new_thing = match obstructions_and_connections {
    [[true, true, false, false], _] | [_, [false, false, true, true]] => b'-',
    [[false, false, true, true], _] | [_, [true, true, false, false]] => b'|',
    [[true, false, true, false], _] | [_, [false, true, false, true]] => b'F',
    [[true, false, false, true], _] | [_, [false, true, true, false]] => b'7',
    [[false, true, true, false], _] | [_, [true, false, false, true]] => b'L',
    [[false, true, false, true], _] | [_, [true, false, true, false]] => b'J',
    _ => c,
  };
  pipes[idx] = new_thing;
  if new_thing != c {
    let [obstruction_top, obstruction_bot, obstruction_left, obstruction_right] = obstructions_and_connections[0];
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

fn get_obstructions_and_connections(pipes: &[u8], idx: usize, width: usize, height: usize) -> [[bool; 4]; 2] {
  let obstruction_top = idx < width || UP_OBSTRUCTIONS.contains(&pipes[idx - width]);
  let obstruction_bot = idx >= (height - 1) * width || DOWN_OBSTRUCTIONS.contains(&pipes[idx + width]);
  let obstruction_left = idx % width == 0 || LEFT_OBSTRUCTIONS.contains(&pipes[idx - 1]);
  let obstruction_right = idx % width == width - 2 || RIGHT_OBSTRUCTIONS.contains(&pipes[idx + 1]);
  let connection_top = idx > width && UP_CONNECTIONS.contains(&pipes[idx - width]);
  let connection_bot = idx < (height - 1) * width && DOWN_CONNECTIONS.contains(&pipes[idx + width]);
  let connection_left = idx % width > 0 && LEFT_CONNECTIONS.contains(&pipes[idx - 1]);
  let connection_right = idx % width < width - 2 && RIGHT_CONNECTIONS.contains(&pipes[idx + 1]);
  [[obstruction_top, obstruction_bot, obstruction_left, obstruction_right], [connection_top, connection_bot, connection_left, connection_right]]
}

fn attempt_pipe(pipes: &mut [u8], idx: usize, width: usize, height: usize) -> bool {
  // TODO: Damn it, we have to make it one continuous circuit, this just repairs it.
  // What we could do is seperate the chunks of '.' into a Vec<Vec<usize>>
  // Then we could do a map of attempt_pipe on each chunk, which would return an iterator of possible combos
  // We add a filter to make sure those individual chunks do not contain a loop on their own
  // Then we iterate over all the combinations until we find one that does the full loop
  if pipes[idx] != b'.' {
    return true;
  }
  // get options
  let obstructions_and_connections = get_obstructions_and_connections(&pipes, idx, width, height);
  let options = get_possible_shapes(&obstructions_and_connections);
  for shape in SHAPES {
    let pipe_value = options & shape;
    if pipe_value == 0 {
      continue;
    }
    // make the change
    pipes[idx] = number_to_pipe(pipe_value);
    let [[obstruction_top, obstruction_bot, obstruction_left, obstruction_right], [connection_top, connection_bot, connection_left, connection_right]] = obstructions_and_connections;
    // attempt further
    if !obstruction_top & !connection_top {
      if !attempt_pipe(pipes, idx - width, width, height) {
        //pipes[idx] = b'.';
        continue;
      }
    }
    if !obstruction_bot & !connection_bot {
      if !attempt_pipe(pipes, idx + width, width, height) {
        //pipes[idx] = b'.';
        continue;
      }
    }
    if !obstruction_left & !connection_left {
      if !attempt_pipe(pipes, idx - 1, width, height) {
        //pipes[idx] = b'.';
        continue;
      }
    }
    if !obstruction_right & !connection_right {
      if !attempt_pipe(pipes, idx + 1, width, height) {
        //pipes[idx] = b'.';
        continue;
      }
    }
    // It worked, I guess
    return true;
  }
  // It didn't work, revert
  pipes[idx] = b'.';
  false
}

fn get_possible_shapes(obstructions_and_connections: &[[bool; 4]; 2]) -> u8 {
  let [[obstruction_top, obstruction_bot, obstruction_left, obstruction_right], [connection_top, connection_bot, connection_left, connection_right]] = obstructions_and_connections;
  let mut options: u8 = 0;
  options += (!obstruction_top && !obstruction_bot && !connection_right && !connection_left) as u8;        // |
  options += ((!obstruction_left && !obstruction_right && !connection_top && !connection_bot) as u8) << 1; // -
  options += ((!obstruction_bot && !obstruction_right && !connection_top && !connection_left) as u8) << 2; // F
  options += ((!obstruction_bot && !obstruction_left && !connection_top && !connection_right) as u8) << 3; // 7
  options += ((!obstruction_top && !obstruction_right && !connection_bot && !connection_left) as u8) << 4; // L
  options += ((!obstruction_top && !obstruction_left && !connection_bot && !connection_right) as u8) << 5; // J
  options
}

// fn pipe_to_number(pipe: u8) -> u8 {
//   match pipe {
//     b'.' => 0,
//     b'|' => 1,
//     b'-' => 2,
//     b'F' => 4,
//     b'7' => 8,
//     b'L' => 16,
//     b'J' => 32,
//     b'#' => 64,
//     _ => 0,
//   }
// }

fn number_to_pipe(number: u8) -> u8 {
  match number {
    0 => b'.',
    1 => b'|',
    2 => b'-',
    4 => b'F',
    8 => b'7',
    16 => b'L',
    32 => b'J',
    64 => b'#',
    _ => 0,
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 9;
  const PART: utils::Part = utils::Part::B;

  #[test]
  fn test_day_09_b() {
    const EXAMPLE_ANSWER: Option<u64> = Some(2663193);
    const ANSWER: Option<u64> = None;
    match utils::run_method::<u64>(&main, DAY, PART, (EXAMPLE_ANSWER, ANSWER)) {
      Err(message) => panic!("{}", message),
      Ok(val) if ANSWER.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  // #[bench]
  // fn bench_day_09_b(b: &mut Bencher) {
  //   let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
  //   b.iter(|| main(input.clone()));
  // }
}
