
use std::collections::HashMap;
use std::fs;
use std::io;

const WAYPOINTS_NUMBER:u8 = 6;
fn calculate_distance(waypoints: &HashMap<u8, u8>, current: u8, target: u8) -> u8 {
    let curr_pos = waypoints[&current];
    let target_pos = waypoints[&target];

    if curr_pos >= target_pos {
      return  WAYPOINTS_NUMBER - curr_pos + target_pos
    } 
        target_pos - curr_pos
    
}


fn main() -> io::Result<()> {
    // 1. Build the HashMap once using byte for the keys
    let waypoints = HashMap::from([
        (b'r', 0),
        (b'o', 1),
        (b'y', 2),
        (b'g', 3),
        (b'b', 4),
        (b'v', 5),
    ]);

    let contents = fs::read_to_string("puzzle.txt")?;
    let mut waypoints_frequency = contents.bytes().fold(HashMap::new(), |mut acc, byte| {
        *acc.entry(byte).or_insert(0) += 1;
        acc
    });
    let mut current = b'r';
    let mut total_distance: u32 = 0;
    for point in contents.trim().bytes() {
        total_distance += calculate_distance(&waypoints, current, point) as u32;
        current = point;

    }

    //rvbgyo
    let longest_path = vec![b'r', b'v', b'b', b'g', b'y', b'o'];
    let mut total_max_distance:u32=0;
    current=b'r';
    for point in &longest_path {
        if let Some(value) = waypoints_frequency.get(point) {
           total_max_distance+= (*value-1)*WAYPOINTS_NUMBER as u32;
           waypoints_frequency.insert(*point, 0);
           total_max_distance += calculate_distance(&waypoints, current, *point ) as u32;
           current=*point;
        }

        
    }

    println!("Total distance: {}", total_distance);
    println!("Toal maximum possible distance: {}", total_max_distance);
    Ok(())
}
