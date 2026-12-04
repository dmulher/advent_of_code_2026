extern crate test;

pub fn main(contents: String) -> u16 {
  count_squares(contents)
}

#[derive(Debug)]
struct Map<'a> {
  bytes: &'a [u8],
  width: usize,
}

impl Map<'_> {
  fn is_tree(&self, x: usize, y: usize) -> bool {
    self.bytes[y * (self.width + 1) + x] == b'#'
  }
}

fn count_squares(contents: String) -> u16 {
  let bytes = contents.as_bytes();
  let width = bytes.iter().position(|&b| b == b'\n').unwrap_or(bytes.len());
  let map = Map { bytes, width };
  let mut total: u16 = 0;
  let mut trees_in_rows: Vec<Vec<usize>> = Vec::with_capacity(width);
  bytes
    .chunks(width + 1)
    .enumerate()
    .for_each(|(y, row)| {
      let mut trees_in_row: Vec<usize> = Vec::with_capacity(width);
      row
        .into_iter()
        .take(width)
        .enumerate()
        .for_each(|(x, cell)| {
          if *cell == b'#' {
            let max_size = y.min(x);
            total += trees_in_row
              .iter()
              .filter(|c| x - *c <= max_size && map.is_tree(**c, y - (x - *c)) && map.is_tree(x, y - (x - *c)))
              .count() as u16;
            total += trees_in_rows
              .iter()
              .enumerate()
              .map(|(bl_y, row)| row
                .iter()
                .filter(|bl_x| x > **bl_x && y > bl_y)
                .filter(|bl_x| {
                  let x_displacement = x - *bl_x;
                  let y_displacement = y - bl_y;
                  x_displacement <= max_size && y_displacement <= max_size && x_displacement <= bl_y && x + y_displacement < width && map.is_tree(*bl_x + y_displacement, bl_y - x_displacement) && map.is_tree(x + y_displacement, y - x_displacement)
                })
                .count()
              )
              .sum::<usize>() as u16;
            trees_in_row.push(x);
          }
        });
      trees_in_rows.push(trees_in_row);
    });
  total
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 3;
  const PART: utils::Part = utils::Part::B;

  #[test]
  fn test_day_03_b() {
    const EXAMPLE_ANSWER: Option<u16> = Some(6);
    const ANSWER: Option<u16> = Some(1594);
    match utils::run_method::<u16>(&main, DAY, PART, (EXAMPLE_ANSWER, ANSWER)) {
      Err(message) => panic!("{}", message),
      Ok(val) if ANSWER.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  #[bench]
  fn bench_day_03_b(b: &mut Bencher) {
    let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
    b.iter(|| main(input.clone()));
  }
}
