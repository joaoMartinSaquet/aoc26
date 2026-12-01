use std::{fs, path};
use std::collections::HashMap;


fn main() -> std::io::Result<()> {
    let filepath = path::Path::new("src/day1/input_part1.text");
    let content = fs::read_to_string(filepath)?;
    let ids = content.split("\n").map(|s| s.parse::<i32>().unwrap()).collect::<Vec<_>>();
    let mut counts = HashMap::new();
    for id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut vec_by_value: Vec<_> = counts.iter().collect();
    
    vec_by_value.sort_by(|a, b| a.1.cmp(b.1));
    println!("{}", vec_by_value.iter().map(|(k, v)| format!("{}: {}", k, v)).collect::<Vec<_>>().join("\n"));

    let mut res = 1;
    for i in 0..3 {

        let (id, _count) = vec_by_value[i];
        res *= id;
        println!("{}: {}", res, id);  
    }

    println!("Result: {}", res);
    Ok(())


}
