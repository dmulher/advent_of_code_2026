use std::collections::HashMap;

extern crate test;

#[derive(Debug, Clone)]
enum Instruction {
  At(Coord),
  From(String, i32, i32),
  Between(String, String),
}

#[derive(Debug, Clone, Copy)]
struct Coord {
  x: u32,
  y: u32,
}

pub fn main(contents: String) -> String {
  find_shovel(contents)
}

fn find_shovel(contents: String) -> String {
  let mut instructions: HashMap<String, Instruction> = contents
    .lines()
    .map(|line| {
      let (name, instr) = line.split_once(" is ").unwrap();
      let name_string = name.to_string();
      if let Some(coord) = instr.strip_prefix("at ") {
        let (x, y) = coord.split_once(',').unwrap();
        (name_string, Instruction::At(Coord{ x: x.parse::<u32>().unwrap(), y: y.parse::<u32>().unwrap() }))
      } else if let Some(between) = instr.strip_prefix("between ") {
        let (a, b) = between.split_once(" and ").unwrap();
        (name_string, Instruction::Between(a.to_string(), b.to_string()))
      } else {
        let (coord, from) = instr.split_once(" from ").unwrap();
        let (x, y) = coord.split_once(',').unwrap();
        (name_string, Instruction::From(from.to_string(), x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap()))
      }
    })
    .collect();
  let shovel_coord = solve("SHOVEL".to_string(), &mut instructions);
  format!("{},{}", shovel_coord.x, shovel_coord.y)
}

fn solve(target: String, instructions: &mut HashMap<String, Instruction>) -> Coord {
  match instructions.get(&target).unwrap().clone() {
    Instruction::At(coord) => coord,
    Instruction::From(from, x_mod, y_mod) => {
      let from_coord = solve(from, instructions);
      let x = if x_mod < 0 { from_coord.x - x_mod.abs() as u32 } else { from_coord.x + x_mod as u32 };
      let y = if y_mod < 0 { from_coord.y - y_mod.abs() as u32 } else { from_coord.y + y_mod as u32 };
      let ans = Coord { x, y };
      instructions.insert(target, Instruction::At(ans));
      ans
    },
    Instruction::Between(a, b) => {
      let a_solve = solve(a, instructions);
      let b_solve = solve(b, instructions);
      let x = (a_solve.x + b_solve.x) / 2;
      let y = (a_solve.y + b_solve.y) / 2;
      let ans = Coord { x, y };
      instructions.insert(target, Instruction::At(ans));
      ans
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 7;
  const PART: utils::Part = utils::Part::A;

  #[test]
  fn test_day_07_a() {
    let example_answer: Option<String> = Some(String::from("10185,13797"));
    let answer: Option<String> = Some(String::from("13156,13841"));
    match utils::run_method::<String>(&main, DAY, PART, (example_answer, answer.clone())) {
      Err(message) => panic!("{}", message),
      Ok(val) if answer.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  #[bench]
  fn bench_day_07_a(b: &mut Bencher) {
    let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
    b.iter(|| main(input.clone()));
  }
}
