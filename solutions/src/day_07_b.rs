use std::collections::{HashMap, VecDeque};

extern crate test;

#[derive(Debug, Clone)]
struct Instruction {
  name: String,
  instruction_type: InstructionType,
  last_solved: Option<String>,
}

#[derive(Debug, Clone)]
enum InstructionType {
  At(Coord),
  From(String, i32, i32),
  Between(String, String),
}

#[derive(Debug, Clone, Copy)]
struct Coord {
  x: i32,
  y: i32,
}

pub fn main(contents: String) -> String {
  find_shovel(contents)
}

fn find_shovel(contents: String) -> String {
  // let mut instructions: HashMap<String, Vec<Instruction>> = HashMap::new();
  let mut solutions: HashMap<String, Coord> = HashMap::new();
  let mut instructions: VecDeque<Instruction> = contents
    .lines()
    .map(|line| {
      let (name, instr) = line.split_once(" is ").unwrap();
      let name_string = name.to_string();
      if let Some(coord) = instr.strip_prefix("at ") {
        let (x, y) = coord.split_once(',').unwrap();
        Instruction{ name: name_string, instruction_type: InstructionType::At(Coord{ x: x.parse::<i32>().unwrap(), y: y.parse::<i32>().unwrap() }), last_solved: None }
      } else if let Some(between) = instr.strip_prefix("between ") {
        let (a, b) = between.split_once(" and ").unwrap();
        Instruction{ name: name_string, instruction_type: InstructionType::Between(a.to_string(), b.to_string()), last_solved: None }
      } else {
        let (coord, from) = instr.split_once(" from ").unwrap();
        let (x, y) = coord.split_once(',').unwrap();
        Instruction{ name: name_string, instruction_type: InstructionType::From(from.to_string(), x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap()), last_solved: None }
      }
    })
    .collect();
  let mut last_solved = None;
  while let Some(mut instruction) = instructions.pop_front() {
    let solution = solved(&instruction, &mut solutions);
    if !solution {
      if let Some(ls) = instruction.last_solved {
        if last_solved.clone().unwrap() == ls {
          break;
        }
      }
      instruction.last_solved = last_solved.clone();
      instructions.push_back(instruction);
    } else if let Some(x_coord) = solutions.get("X") {
      return format!("{},{}", x_coord.x, x_coord.y);
    } else {
      last_solved = Some(instruction.name);
    }
  }
  println!("{:?}", solutions);
  format!("Something went very wrong")
}

fn solved(instruction: &Instruction,  solutions: &mut HashMap<String, Coord>) -> bool {
  match instruction.instruction_type {
    InstructionType::At(coord) => {
      if !solutions.contains_key(&instruction.name) {
        solutions.insert(instruction.name.clone(), coord);
      }
      true
    },
    InstructionType::From(ref from, x_mod, y_mod) => {
      let to_solved = solutions.get(&instruction.name);
      let from_solved = solutions.get(from);
      match (to_solved, from_solved) {
        (Some(_), Some(_)) => true,
        (None, None) => false,
        (Some(&to_coord), None) => {
          let x = to_coord.x - x_mod;
          let y = to_coord.y - y_mod;
          solutions.insert(from.to_string(), Coord { x, y });
          true
        },
        (None, Some(&from_coord)) => {
          let x = from_coord.x + x_mod;
          let y = from_coord.y + y_mod;
          solutions.insert(instruction.name.clone(), Coord { x, y });
          true
        }
      }
    },
    InstructionType::Between(ref a, ref b) => {
      let c_solve = solutions.get(&instruction.name);
      let a_solve = solutions.get(a);
      let b_solve = solutions.get(b);
      match (a_solve, b_solve, c_solve) {
        (Some(_), Some(_), Some(_)) => true,
        (Some(a_coords), Some(b_coords), _) => {
          let x = (a_coords.x + b_coords.x) / 2;
          let y = (a_coords.y + b_coords.y) / 2;
          solutions.insert(instruction.name.clone(), Coord { x, y });
          true
        },
        (Some(a_coords), None, Some(c_coords)) => {
          let x = c_coords.x + (c_coords.x - a_coords.x);
          let y = c_coords.y + (c_coords.y - a_coords.y);
          solutions.insert(b.clone(), Coord { x, y });
          true
        },
        (None, Some(b_coords), Some(c_coords)) => {
          let x = c_coords.x + (c_coords.x - b_coords.x);
          let y = c_coords.y + (c_coords.y - b_coords.y);
          solutions.insert(a.clone(), Coord { x, y });
          true
        },
        _ => false,
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 7;
  const PART: utils::Part = utils::Part::B;

  #[test]
  fn test_day_07_b() {
    let example_answer: Option<String> = Some(String::from("1,1"));
    let answer: Option<String> = None;
    match utils::run_method::<String>(&main, DAY, PART, (example_answer, answer.clone())) {
      Err(message) => panic!("{}", message),
      Ok(val) if answer.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  #[bench]
  fn bench_day_07_b(b: &mut Bencher) {
    let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
    b.iter(|| main(input.clone()));
  }
}
