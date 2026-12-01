use std::collections::HashMap;
use std::collections::BinaryHeap;
use std::fs;
use std::cmp::Reverse;
use std::io;
fn main()-> io::Result<()>  {
    let mut id_freq: HashMap<u32, u32> = HashMap::new(); 
    let mut top3 = BinaryHeap::with_capacity(4);
    let mut min3 = BinaryHeap::with_capacity(4);
    // make sure you are in the correct directory where id_list.txt is located when running dis.
    let contents = fs::read_to_string("id_list.txt")?; 
    let ids: Vec<u32> = contents
        .lines()
        .filter_map(|line| line.parse::<u32>().ok())
        .collect();
    for id in &ids {
     *id_freq.entry(*id).or_insert(0) += 1;
    }
    for(id, freq) in &id_freq {
        top3.push(Reverse((freq, id)));
        min3.push((freq, id));
        if top3.len() > 3 {
            top3.pop();
            min3.pop();

        }
    }
   let p1_answer = top3.into_iter().map(|Reverse((_,id))| id).fold(1, |acc, id| acc * id); 
   let p2_answer = min3.iter().fold(1, |acc, (_,id)| acc * *id); 
   print!("Part 1 solution: {}\nPart 2 solution: {}", p1_answer, p2_answer);
   
       Ok(())
}
