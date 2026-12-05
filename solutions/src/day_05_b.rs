extern crate test;

// Current bench: ~12,000,000ns

pub fn main(contents: String) -> u64 {
  get_microwave_buttons(contents)
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Button {
  Append(u8),
  Multiply(u8),
  Divide(u8),
  Replace(u8, u8),
  Oct,
  Backspace,
}

fn string_to_button(str: &str) -> Button {
  if str.contains("->") {
    let (from, to) = str.split_once("->").unwrap();
    Button::Replace(from.parse::<u8>().unwrap(), to.parse::<u8>().unwrap())
  } else if str.starts_with('*') {
    Button::Multiply(str.strip_prefix('*').unwrap().parse::<u8>().unwrap())
  } else if str.starts_with('/') {
    Button::Divide(str.strip_prefix('/').unwrap().parse::<u8>().unwrap())
  } else if str == "oct" {
    Button::Oct
  } else if str == "bksp" {
    Button::Backspace
  } else {
    Button::Append(str.parse::<u8>().unwrap())
  }
}

fn apply_button(state: u32, button: &Button) -> u32 {
  let outcome = match button {
    Button::Append(num) => state * 10 + (*num as u32),
    Button::Multiply(num) => state * (*num as u32),
    Button::Divide(num) => state / (*num as u32),
    Button::Replace(from, to) => state.to_string().replace(&from.to_string(), &to.to_string()).parse::<u32>().unwrap(),
    Button::Oct => format!("{state:o}").parse::<u32>().unwrap(),
    Button::Backspace => state / 10
  };
  if outcome > 9999 { state } else { outcome }
}

fn get_microwave_buttons(contents: String) -> u64 {
  let buttons = contents.strip_prefix("[").unwrap().strip_suffix("]").unwrap().split("] [").map(string_to_button);
  let mut seen_states: Vec<u32> = vec![0];
  let mut total: u64 = 0;
  let mut states_to_explore: Vec<u32> = vec![0];
  while let Some(state) = states_to_explore.pop() {
    for button in buttons.clone() {
      let new_state = apply_button(state, &button);
      if !seen_states.contains(&new_state) {
        seen_states.push(new_state);
        states_to_explore.push(new_state);
        total += new_state as u64;
      }
    }
  }
  total
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 5;
  const PART: utils::Part = utils::Part::B;

  #[test]
  fn test_day_05_b() {
    const EXAMPLE_ANSWER: Option<u64> = Some(35332647);
    const ANSWER: Option<u64> = Some(45651060);
    match utils::run_method::<u64>(&main, DAY, PART, (EXAMPLE_ANSWER, ANSWER)) {
      Err(message) => panic!("{}", message),
      Ok(val) if ANSWER.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  #[bench]
  fn bench_day_05_b(b: &mut Bencher) {
    let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
    b.iter(|| main(input.clone()));
  }
}
