use std::io::{self, Write};
use std::collections::HashSet;
#[derive(Debug)]
enum Operator{
    Oct,
    Bksp,
    Append(i32),
    Transform(i32,i32),
    Multiply(i32),
    Divide(i32),



}
fn searchDP(ops: &[Operator], mut x: i32, mut visited: &mut Vec<bool>){
    if visited[x as usize] {
        return;
    }
    visited[x as usize] = true;
    //println!{"depth {depth}, x: {x}"};
    for op in ops{
        match op{
            Operator::Oct=> {
                let mut xClone = x;
                let mut acc = 0;
                let mut power = 1;
                while xClone > 0{
                    acc += (xClone % 8) * power;
                    power *= 10;
                    xClone /= 8;
                }
                //println!("Oct: {x} -> {acc}");
                //foundNums.insert(acc);
                //replace set insertion with boundary check + dp insertion
                if acc > 9999{
                    continue;
                }
                searchDP(&ops, acc, &mut visited);
            },
            Operator::Bksp=> {
                let y = x/10;
                //println!("Bksp: {x} -> {y}");
                //foundNums.insert(y);
                if y > 9999{
                    continue;
                }
                searchDP(&ops, y, &mut visited);
            },
            Operator::Append(a)=> {
                let y = x * 10 + a;
                //foundNums.insert(y);
                if y > 9999{
                    continue;
                }
                searchDP(&ops,y, &mut visited);

            },
            Operator::Transform(a,b)=> {
                let mut xClone = x;
                let mut acc = 0;
                let mut power = 1;
                //special case when a is 0
                if xClone == 0{
                    let mut digit = xClone % 10;
                    if digit == *a{
                        digit = *b;
                    }
                    acc += digit * power;
                    power *= 10;
                    xClone/= 10;
                }
                while xClone > 0{
                    let mut digit = xClone % 10;
                    if digit == *a{
                        digit = *b;
                    }
                    acc += digit * power;
                    power *= 10;
                    xClone/= 10;
                }
                //println!("Transform: {x} -> {acc}");
                //foundNums.insert(acc);
                if acc > 9999{
                    continue;
                }
                searchDP(&ops,acc, &mut visited);


            },
            Operator::Multiply(a)=> {
                let y = x * a;
                //foundNums.insert(y);
                if y > 9999{
                    continue;
                }
                searchDP(&ops,y, &mut visited);
            },
            Operator::Divide(a)=> {
                let y = x / a;
                //foundNums.insert(y);
                if y > 9999{
                    continue;
                }
                searchDP(&ops,y, &mut visited);
            },
        }
    }
}

fn search(ops: &[Operator], mut foundNums: &mut HashSet<i32>, mut x: i32, depth: i32){
    if depth == 3 {
        return;
    }
    println!{"depth {depth}, x: {x}"};
    for op in ops{
        match op{
            Operator::Oct=> {
                let mut xClone = x;
                let mut acc = 0;
                let mut power = 1;
                while xClone > 0{
                    acc += (xClone % 8) * power;
                    power *= 10;
                    xClone /= 8;
                }
                println!("Oct: {x} -> {acc}");
                foundNums.insert(acc);
                search(&ops, &mut foundNums, acc, depth + 1);
            },
            Operator::Bksp=> {
                let y = x/10;
                //println!("Bksp: {x} -> {y}");
                foundNums.insert(y);
                search(&ops, &mut foundNums, y, depth + 1);
            },
            Operator::Append(a)=> {
                let y = x * 10 + a;
                foundNums.insert(y);
                search(&ops, &mut foundNums,y, depth + 1);

            },
            Operator::Transform(a,b)=> {
                let mut xClone = x;
                let mut acc = 0;
                let mut power = 1;
                //special case when a is 0
                if xClone == 0{
                    let mut digit = xClone % 10;
                    if digit == *a{
                        digit = *b;
                    }
                    acc += digit * power;
                    power *= 10;
                    xClone/= 10;
                }
                while xClone > 0{
                    let mut digit = xClone % 10;
                    if digit == *a{
                        digit = *b;
                    }
                    acc += digit * power;
                    power *= 10;
                    xClone/= 10;
                }
                //println!("Transform: {x} -> {acc}");
                foundNums.insert(acc);
                search(&ops, &mut foundNums,acc, depth + 1);


            },
            Operator::Multiply(a)=> {
                let y = x * a;
                foundNums.insert(y);
                search(&ops, &mut foundNums,y, depth + 1);
            },
            Operator::Divide(a)=> {
                let y = x / a;
                foundNums.insert(y);
                search(&ops, &mut foundNums,y, depth + 1);
            },
        }
    }
}

fn main() -> io::Result<()> {
    println!("Welcome to Day5 of AOC2026: ");
    io::stdout().flush()?; // Ensures the prompt prints before waiting for input
    
    let mut input = String::new();
    let mut ops = Vec::new();
    let bytes_read = io::stdin().read_line(&mut input)?;
    for opButton in input.trim().split(' '){ //O(N*N)
        let opString = &opButton[1..opButton.len()-1]; //remove '[' & ']'
        if opString == "oct"{
            ops.push(Operator::Oct);
            continue;
        }
        if opString == "bksp"{
            ops.push(Operator::Bksp);
            continue;
        }
        if opString.as_bytes()[0] == b'*'{
            let coefficient: i32 = opString[1..].parse().unwrap();
            ops.push(Operator::Multiply(coefficient));
            continue;
        }
        if opString.as_bytes()[0] == b'/'{
            let coefficient: i32 = opString[1..].parse().unwrap();
            ops.push(Operator::Divide(coefficient));
            continue;
        }
        //check delimeter...
        let coefficients: Vec<&str> = opString.split("->").collect(); //o(n).... bruh 2 of of n
        if coefficients.len() == 2{
            ops.push(Operator::Transform(coefficients[0].parse().unwrap(), coefficients[1].parse().unwrap()));
            continue;
        }
        if coefficients.len() == 1{
            ops.push(Operator::Append(coefficients[0].parse().unwrap()));
            continue;
        }
        

    }
    for op in &ops{
        println!("{op:?}");
    }
    let mut foundNums: HashSet<i32> = HashSet::new();
    foundNums.insert(0); //base case sort of
    search(&ops, &mut foundNums, 0, 0);
    let mut sum = 0;
    println!("{foundNums:?}");
    for num in &foundNums{
        sum += num;
    }
    println!("Part1: {sum}");

    //part 2 dp save state instead of depth
    let mut v = vec![false; 10000]; //visited
    searchDP(&ops, 0, &mut v);
    let mut sum2 = 0;
    for i in 0..10000{
        if v[i as usize]{
            sum2 += i;
        }
    }
    println!("{sum2}");
    Ok(())
}
