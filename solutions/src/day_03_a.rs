extern crate test;

// Current benchmark: ~6,500-8,500ns

pub fn main(contents: String) -> u16 {
  count_squares(contents)
}


#[derive(Debug)]
struct Map<'a> {
  bytes: &'a [u8],
  width: usize,
}

impl Map<'_> {
  fn is_tree(&self, x: &usize, y: &usize) -> bool {
    self.bytes[y * (self.width + 1) + x] == b'#'
  }
}

fn count_squares(contents: String) -> u16 {
  let bytes = contents.as_bytes();
  let width = bytes.iter().position(|&b| b == b'\n').unwrap_or(bytes.len());
  let map = Map { bytes, width };
  let mut total: u16 = 0;
  let mut trees_in_row: Vec<usize> = Vec::with_capacity(width);
  bytes
    .chunks(width + 1)
    .enumerate()
    .for_each(|(y, row)| {
      trees_in_row.clear();
      row
        .into_iter()
        .take(width)
        .enumerate()
        .for_each(|(x, cell)| {
          if *cell == b'#' {
            total += trees_in_row
              .iter()
              .filter(|c| x - *c <= y && map.is_tree(c, &(y - (x - *c))) && map.is_tree(&x, &(y - (x - *c))))
              .count() as u16;
            trees_in_row.push(x);
          }
        });
    });
  total
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 3;
  const PART: utils::Part = utils::Part::A;

  #[test]
  fn test_day_03_a() {
    const EXAMPLE_ANSWER: Option<u16> = Some(5);
    const ANSWER: Option<u16> = Some(364);
    match utils::run_method::<u16>(&main, DAY, PART, (EXAMPLE_ANSWER, ANSWER)) {
      Err(message) => panic!("{}", message),
      Ok(val) if ANSWER.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  #[bench]
  fn bench_day_03_a(b: &mut Bencher) {
    let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
    b.iter(|| main(input.clone()));
  }
}
