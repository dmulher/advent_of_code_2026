use std::collections::HashMap;

extern crate test;

pub fn main(contents: String) -> String {
  find_centre_light(contents)
}

fn find_centre_light(contents: String) -> String {
  let mut connections: HashMap<u16, Vec<u16>> = HashMap::new();
  contents
    .lines()
    .for_each(|line| {
      let (from, to) = line.split_once('-').unwrap();
      let from = from.parse::<u16>().unwrap();
      let all_to: Vec<u16> = to.split(',').map(|to| to.parse::<u16>().unwrap()).collect();
      connections
        .entry(from)
        .and_modify(|val| for to_conn in all_to.clone() {val.push(to_conn)})
        .or_insert(all_to.clone());
      for connection in all_to {
        connections
          .entry(connection)
          .and_modify(|val| val.push(from))
          .or_insert(vec![from]);
      }
    });
  let start_corner = connections.iter().skip_while(|item| item.1.len() > 2).next().unwrap();
  let (side_1, length) = get_side_and_length(&connections, vec![*start_corner.0, start_corner.1[0]], start_corner.0, (&start_corner.1[0], &connections[&start_corner.1[0]]), 2);
  let (side_2, _) = get_side_and_length(&connections, vec![*start_corner.0, start_corner.1[1]], start_corner.0, (&start_corner.1[1], &connections[&start_corner.1[1]]), 2);
  let mut side_2_iter = side_2.into_iter().skip(1);
  let mut grid: Vec<Vec<u16>> = Vec::with_capacity(length);

  grid.push(side_1.clone());
  // for c in side_2.iter().skip(1) {
  //   let row = Vec::with_capacity(length);
  //   row.push(*c);
  //   grid.push(row);
  // }

  let mut placed: Vec<u16> = vec![];
  let mut one_location = None;
  let mut two_location = None;
  let mut three_location = None;
  let mut target_location = None;
  let mut next_placement = (1usize, 1usize);
  let mut curr_row = Vec::with_capacity(length);
  curr_row.push(side_2_iter.next().unwrap());
  let mut prev_conn = connections.get(&curr_row[0]).unwrap();
  let mut prev_row = side_1;

  println!("{} -> {:?}", length, connections);

  while !(one_location.is_some() && two_location.is_some() && three_location.is_some() && target_location.is_some()) {
    let up_conn: &Vec<u16> = &connections[&prev_row[next_placement.1]];
    println!("{:?}", prev_row);
    println!("{:?} - {:?} - {:?}", next_placement, up_conn, prev_conn);
    let next_id = prev_conn.iter().skip_while(|&left_conn| !up_conn.contains(left_conn) || prev_row.contains(left_conn)).next().unwrap();
    curr_row.push(*next_id);
    if *next_id == 1 {
      one_location = Some(next_placement);
    } else if *next_id == 2 {
      two_location = Some(next_placement);
    } else if *next_id == 3 {
      three_location = Some(next_placement);
    } else if *next_id == 2026 {
      target_location = Some(next_placement);
    }

    if next_placement.1 + 1 == length {
      grid.push(curr_row.clone());
      if next_placement.0 + 1 == length {
        break;
      }
      prev_row = curr_row.clone();
      curr_row = Vec::with_capacity(length);
      let start = side_2_iter.next().unwrap();
      curr_row.push(start);
      prev_conn = &connections[&start];
      next_placement = (next_placement.0 + 1, 1);
    } else {
      prev_conn = &connections[next_id];
      next_placement = (next_placement.0, next_placement.1 + 1);
    }
  }

  for row in grid {
    println!("{:?}", row);
  }
  "a".to_string()
  // TODO: Gotta flip and rotate it
}

fn get_side_and_length(connections: &HashMap<u16, Vec<u16>>, mut path: Vec<u16>, prev: &u16, curr: (&u16, &Vec<u16>), curr_length: u16) -> (Vec<u16>, usize) {
  for idx in curr.1.iter().filter(|&idx| idx != prev) {
    let val = &connections[idx];
    if val.len() == 2 {
      // we found the next corner
      path.push(*idx);
      return (path, (curr_length + 1) as usize);
    } else if val.len() == 3 {
      path.push(*idx);
      return get_side_and_length(connections, path, curr.0, (idx, &val), curr_length + 1);
    }
  }
  panic!("Something went really wrong!");
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 6;
  const PART: utils::Part = utils::Part::B;

  #[test]
  fn test_day_06_b() {
    let example_answer: Option<String> = Some(String::from("12,22"));
    let answer: Option<String> = None;
    match utils::run_method::<String>(&main, DAY, PART, (example_answer, answer.clone())) {
      Err(message) => panic!("{}", message),
      Ok(val) if answer.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  // #[bench]
  // fn bench_day_06_b(b: &mut Bencher) {
  //   let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
  //   b.iter(|| main(input.clone()));
  // }
}
