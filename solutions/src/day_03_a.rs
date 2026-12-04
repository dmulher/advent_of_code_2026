extern crate test;

pub fn main(contents: String) -> u16 {
  count_squares(contents)
}

fn count_squares(contents: String) -> u16 {
  let mut trees_in_rows: Vec<Vec<usize>> = vec![];
  let mut working_row: Vec<usize> = vec![];
  let mut row = 0;
  let mut col = 0;
  let mut total: u16 = 0;
  contents
    .as_bytes()
    .into_iter()
    .for_each(|c| {
      if *c == b'\n' {
        row += 1;
        col = 0;
        trees_in_rows.push(working_row.clone());
        working_row = vec![];
      } else {
        if *c == b'#' {
          if col > 0 && row > 0 {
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
  println!("{:?}", trees_in_rows);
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
