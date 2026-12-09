extern crate test;

pub fn main(contents: String) -> String {
  get_password(contents)
}

fn get_password(contents: String) -> String {
  let mut lines = contents.lines();
  let seed = lines.next().unwrap().strip_prefix("Seed: ").unwrap();
  let password_start = lines.next().unwrap().strip_prefix("Password start: ").unwrap().parse::<usize>().unwrap();
  let password_length = lines.next().unwrap().strip_prefix("Password length: ").unwrap().parse::<usize>().unwrap();
  let total_length = password_start + password_length;
  let mut full_string = seed.to_string();
  let mut i = 0usize;
  let mut pointer = 0usize;
  while full_string.len() < total_length {
    i += 1;
    let initial_append = full_string.chars().skip(pointer).take(i).collect::<String>();
    let append = initial_append.chars().rev();
    full_string.extend(append);
    pointer += 1;
  }
  full_string.chars().skip(password_start - 1).take(password_length).collect()
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 8;
  const PART: utils::Part = utils::Part::A;

  #[test]
  fn test_day_08_a() {
    let example_answer: Option<String> = Some("dceacbed".to_string());
    let answer: Option<String> = Some("fhpqmsdhpqnfqmfh".to_string());
    match utils::run_method::<String>(&main, DAY, PART, (example_answer, answer.clone())) {
      Err(message) => panic!("{}", message),
      Ok(val) if answer.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  #[bench]
  fn bench_day_08_a(b: &mut Bencher) {
    let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
    b.iter(|| main(input.clone()));
  }
}
