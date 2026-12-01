use std::io::{self, Write};
use std::collections::HashMap;
// use std::env;
// use std::fs;



struct ここ{
    id: i32,
    freq: i32,
}
fn main() -> io::Result<()>{
     print!("Welcome to Day1 of AOC2026: ");
    io::stdout().flush()?; // Ensures the prompt prints before waiting for input

    let mut sum: i32 = 0;
    let mut input = String::new();
    let mut freqs = HashMap::new();
    loop{
        input.clear();
        let bytes_read = io::stdin().read_line(&mut input)?;
        if bytes_read == 0{
            break;
        }
        let number: i32 =  input.trim().parse().expect("number bruh");
        let freq = freqs.get(&number).copied().unwrap_or(0);
        freqs.insert(number, freq + 1);
        sum += number;
        
    }
    let mut vec = Vec::new();

    for (k,v) in &freqs{
        let goon = ここ{
            id: *k,
            freq: *v,
        };
        vec.push(goon);
        //print!{"{k}, {v}\n"};
    }
    vec.sort_by(|a,b| b.freq.cmp(&a.freq));
    let mut product:i32 = 1;
    let mut product2: i32 =1;
    let mut i = 0;
    let n = vec.len();
    for item in &vec {
        
        
        
        if i < 3{
            product *= item.id;
        }
        if i >= n - 3{
            product2 *= item.id;
        }
        i += 1;
        println!("{}, {}", item.id, item.freq);
    }
    println!{"{product}"};
    println!{"{product2}"};

    Ok(())
}
