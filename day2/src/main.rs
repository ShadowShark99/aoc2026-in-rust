use std::io::{self, Write};
use std::{collections::HashMap, sync::LazyLock};

static color_id: LazyLock<HashMap<char, i32>> = LazyLock::new(||{HashMap::from([
    ('r',0),
    ('o',1),
    ('y',2),
    ('g',3),
    ('b',4),
    ('v',5),
])
});

static color_id_rev: LazyLock<HashMap<i32, char>> = LazyLock::new(||{HashMap::from([
    (0, 'r'),
    (1, 'o'),
    (2,'y'),
    (3,'g'),
    (4,'b'),
    (5,'v'),
])
});
    

fn counting_sort_roygbv(roygbv: String) -> String{
    let mut charCounts = [0; 6];
    for c in roygbv.chars(){
        if(c != 'r' && c != 'o' && c != 'y' && c != 'g' && c != 'b' && c != 'v') {continue;}
        let cval: usize = color_id.get(&c).copied().unwrap_or(0).try_into().unwrap();
        println!("increment count for {c}");
        charCounts[cval] += 1;
    }
    let mut ret = String::new();
    for i in (0..6).rev(){
        let j = (i + 1) % 6;
        let valc = color_id_rev.get(&j).copied().unwrap_or('r');
        
        let mut charCount = charCounts[j.try_into().unwrap_or(0)];
        println!("{charCount}");
        while charCount > 0{
            charCount -= 1;
            ret.push(valc);
        }
        //ret.push(valc);

    }
    return ret;

}

fn calc_distance(input: String) -> i32{
    let mut distance = 0;
    let mut prev = 'r';
    for c in input.chars(){
        if c == '\n'{
            break;
        }
        //println!("{c}");
        let cval = color_id.get(&c).copied().unwrap_or(0);
        let pval = color_id.get(&prev).copied().unwrap_or(0);
        //println!("{} - {} = {} ", cval, pval, cval - pval);
        distance += (cval- pval + 5) % 6 + 1;
        prev = c;
    }
    distance
}

fn main() -> io::Result<()>{
    //map of colors to indexes
    // let color_id = HashMap::from([
    //     ('r',0),
    //     ('o',1),
    //     ('y',2),
    //     ('g',3),
    //     ('b',4),
    //     ('v',5),
    // ]);
    

    println!("Welcome to Day2 of AOC2026: ");
    io::stdout().flush()?; // Ensures the prompt prints before waiting for input
    
    let mut input = String::new();
    let bytes_read = io::stdin().read_line(&mut input)?;
    let mut part2 = input.clone();


    let part1distance = calc_distance(input);
    println!("{part1distance}");

    let mut sorted = counting_sort_roygbv(part2);
    let part2distance = calc_distance(sorted);
    println!("{part2distance}");
    

    //implement counting sort for rust

    
    Ok(())
}
