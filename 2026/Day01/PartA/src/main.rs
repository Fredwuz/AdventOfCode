use std::io;
use countmap::CountMap;

fn main() -> io::Result<()> {
    println!("START");
    let lines = io::stdin().lines();
    let mut hits: CountMap<String> = CountMap::new();
    for line in lines {
        hits.insert_or_increment(line?);
    };

    let mut hash_vec: Vec<(&String, &u64)> = hits.iter().collect();
    hash_vec.sort_by(|a, b| b.1.cmp(a.1));

    let mut result1 = 1;
    for hit in hash_vec.iter().take(3){
        //println!("Index: {}, Values: {}", hit.0, hit.1);
        result1 = result1 * hit.0.parse::<i32>().unwrap()
    }
    let mut result2 = 1;
    for hit in hash_vec.iter().rev().take(3){
        //println!("Index: {}, Values: {}", hit.0, hit.1);
        result2 = result2 * hit.0.parse::<i32>().unwrap()
    }
    println!("Result1: {}, Result2: {}", result1, result2);

    println!("END");
    Ok(())
}