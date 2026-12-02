use std::fmt;
use std::fs::read_to_string;

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}
    
    
#[derive(Debug,Copy,Clone)]
struct Counter {
    id: i32,
    count: i32,
}

impl fmt::Display for Counter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.id, self.count)
    }
}

fn main() {
    let mut counts:Vec<Counter> = Vec::new();
    
    let lines = read_lines("input");
    
    for line in lines {
        let id:i32 = line.parse::<i32>().unwrap();
        
        let position = counts.iter().position(|x| x.id == line.parse::<i32>().unwrap());
        
        if let Some(id) = position {
            counts[id].count = counts[id].count + 1;
        } else {
            counts.push(Counter{id: id, count: 1});
        }
    }
        
    counts.sort_by(|a,b| b.count.cmp(&a.count));
    
    /*for counter in &counts {
        println!("{}", counter);
    }*/
    
    let result = counts[0].id * counts[1].id * counts[2].id;
    println!("Result: `{}`", result);
}
