use std::collections::HashMap;

extern crate test;

pub fn main(contents: String) -> u16 {
  find_centre_light(contents)
}

fn find_centre_light(contents: String) -> u16 {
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
  let (side, length) = get_side_and_length(&connections, vec![*start_corner.0, start_corner.1[0]], start_corner.0, (&start_corner.1[0], &connections[&start_corner.1[0]]), 2);
  find_centre(&connections, side, length)
}

fn get_side_and_length(connections: &HashMap<u16, Vec<u16>>, mut path: Vec<u16>, prev: &u16, curr: (&u16, &Vec<u16>), curr_length: u16) -> (Vec<u16>, u16) {
  for idx in curr.1.iter().filter(|&idx| idx != prev) {
    let val = &connections[idx];
    if val.len() == 2 {
      // we found the next corner
      path.push(*idx);
      return (path, curr_length + 1);
    } else if val.len() == 3 {
      path.push(*idx);
      return get_side_and_length(connections, path, curr.0, (idx, &val), curr_length + 1);
    }
  }
  panic!("Something went really wrong!");
}

fn find_centre(connections: &HashMap<u16, Vec<u16>>, side: Vec<u16>, length: u16) -> u16 {
  let mid_idx = length as usize / 2;
  let mut prev = side[mid_idx];
  let prev_left_idx = side[mid_idx-1];
  let mut prev_left = (prev_left_idx, connections.get(&prev_left_idx).unwrap());
  let prev_right_idx = side[mid_idx+1];
  let mut prev_right = (prev_right_idx, connections.get(&prev_right_idx).unwrap());
  let curr_idx = connections.get(&prev).unwrap().into_iter().filter(|&&idx| idx != prev_left.0 && idx != prev_right.0).next().unwrap();
  let mut curr = (*curr_idx, connections.get(&curr_idx).unwrap());
  let mut remaining = length / 2 - 1;
  let mut next = curr;
  while remaining > 0 {
    for next_conn in curr.1.clone() {
      if next_conn == prev {
        continue;
      } else if prev_left.1.contains(&next_conn) {
        prev_left = (next_conn, connections.get(&next_conn).unwrap());
      } else if prev_right.1.contains(&next_conn) {
        prev_right = (next_conn, connections.get(&next_conn).unwrap());
      } else {
        next = (next_conn, connections.get(&next_conn).unwrap());
      }
    }
    prev = curr.0;
    curr = next;
    remaining -= 1;
  }
  curr.0
}

#[cfg(test)]
mod tests {
  use super::*;
  use test::Bencher;
  use utils::read_file_to_string;

  const DAY: u8 = 6;
  const PART: utils::Part = utils::Part::A;

  #[test]
  fn test_day_06_a() {
    const EXAMPLE_ANSWER: Option<u16> = Some(6);
    const ANSWER: Option<u16> = None;
    match utils::run_method::<u16>(&main, DAY, PART, (EXAMPLE_ANSWER, ANSWER)) {
      Err(message) => panic!("{}", message),
      Ok(val) if ANSWER.is_none() => println!("Answer for day {DAY}-{} = {val}", PART.lower_name()),
      _ => (),
    }
  }

  #[bench]
  fn bench_day_06_a(b: &mut Bencher) {
    let input = read_file_to_string(utils::get_file_name(DAY, None).as_str());
    b.iter(|| main(input.clone()));
  }
}
