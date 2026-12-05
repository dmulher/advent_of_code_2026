use std::collections::HashSet;

extern crate test;

// Current bench: ~19,000-20,000ns

pub fn main(contents: String) -> u64 {
  get_microwave_buttons(contents)
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Button {
  Append(u16),
  Multiply(u16),
  Divide(u16),
  Replace(u16, u16),
  Oct,
  Backspace,
}

fn string_to_button(str: &str) -> Button {
  if str.contains("->") {
    let (from, to) = str.split_once("->").unwrap();
    Button::Replace(from.parse::<u16>().unwrap(), to.parse::<u16>().unwrap())
  } else if str.starts_with('*') {
    Button::Multiply(str.strip_prefix('*').unwrap().parse::<u16>().unwrap())
  } else if str.starts_with('/') {
    Button::Divide(str.strip_prefix('/').unwrap().parse::<u16>().unwrap())
  } else if str == "oct" {
    Button::Oct
  } else if str == "bksp" {
    Button::Backspace
  } else {
    Button::Append(str.parse::<u16>().unwrap())
  }
}

fn apply_button(state: u16, button: &Button) -> u16 {
  match button {
    Button::Append(num) => state * 10 + num,
    Button::Multiply(num) => state * num,
    Button::Divide(num) => state / num,
    Button::Replace(from, to) => state.to_string().replace(&from.to_string(), &to.to_string()).parse::<u16>().unwrap(),
    Button::Oct => format!("{state:o}").parse::<u16>().unwrap(),
    Button::Backspace => state / 10
  }
}

fn get_microwave_buttons(contents: String) -> u64 {
  let buttons = contents.strip_prefix("[").unwrap().strip_suffix("]").unwrap().split("] [").map(string_to_button);
  let mut outcomes: HashSet<u16> = HashSet::new();
  for a in buttons.clone() {
    let a_state = apply_button(0, &a);
    outcomes.insert(a_state);
    for b in buttons.clone() {
      let b_state = apply_button(a_state, &b);
      outcomes.insert(b_state);
      for c in buttons.clone() {
        let c_state = apply_button(b_state, &c);
        outcomes.insert(c_state);
      }
    }
  }
  outcomes.into_iter().sum::<u16>() as u64
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 5;
  const PART: utils::Part = utils::Part::A;

  #[test]
  fn test_day_05_a() {
    const EXAMPLE_ANSWER: Option<u64> = Some(4268);
    const ANSWER: Option<u64> = Some(17893);
    match utils::run_method::<u64>(&main, DAY, PART, (EXAMPLE_ANSWER, ANSWER)) {
      Err(message) => panic!("{}", message),
      Ok(val) if ANSWER.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  #[bench]
  fn bench_day_05_a(b: &mut Bencher) {
    let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
    b.iter(|| main(input.clone()));
  }
}
