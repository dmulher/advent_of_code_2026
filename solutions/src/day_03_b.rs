extern crate test;

pub fn main(contents: String) -> u32 {
  count_squares(contents)
}

fn count_squares(contents: String) -> u32 {
  let mut trees_in_rows: Vec<Vec<usize>> = vec![];
  let mut working_row: Vec<usize> = vec![];
  let mut row = 0;
  let mut col = 0;
  let mut total: u32 = 0;
  let mut width = 0;
  contents
    .as_bytes()
    .into_iter()
    .for_each(|c| {
      if *c == b'\n' {
        if width == 0 {
          width = col + 1;
        }
        row += 1;
        col = 0;
        trees_in_rows.push(working_row.clone());
        working_row = vec![];
      } else {
        if *c == b'#' {
          if col > 0 && row > 0 {
            for i in 0..row {
              for j in 0..col {
                // (i, j) is the skewed bottom-left corner
                // assuming we are always working with the bottom-right, with lowest taking priority
                // We are going to keep the normal check for axis aligned squares, so ignore straight up and left
                if trees_in_rows[i].contains(&j) {
                  let y = row - i;
                  let x = col - j;
                  if x <= i && col + y < width && trees_in_rows[i - x].contains(&(j + y)) && trees_in_rows[row - x].contains(&(col + y)) {
                    total += 1;
                  }
                }
              }
            }
            working_row.iter().for_each(|c| {
              let square_length = col - c;
              if square_length > row {
                return;
              }
              let r = row - square_length;
              if trees_in_rows[r].contains(&col) && trees_in_rows[r].contains(&c) {
                total += 1;
              }
            });
          }
          working_row.push(col);
        }
        col += 1;
      }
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
    const EXAMPLE_ANSWER: Option<u32> = Some(6);
    const ANSWER: Option<u32> = Some(1594);
    match utils::run_method::<u32>(&main, DAY, PART, (EXAMPLE_ANSWER, ANSWER)) {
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
