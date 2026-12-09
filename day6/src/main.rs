use std::io::{self, Write};
use std::collections::{HashSet, HashMap};
use std::collections::VecDeque;
use std::cmp;

struct Cell{
    n: usize,
    dist: usize,
}

fn dfs(n: usize, adj: &Vec<Vec<usize>>, mut visited: &mut Vec<bool>, mut dfo: &mut Vec<usize>) -> usize{
    if visited[n]{
        return dfo[n];
    }
    
    if adj[n].len() < 4{ //outside node
        dfo[n] = 0;
        visited[n] = true;//visited is going to act as processed
        //return dfo[n];
    }
    //search 4 direcitons
    let mut minDistance = 10000;
    dfo[n] = 1; //has to be at least 1
    println!("found 4");
    for u in &adj[n]{

        let dist = dfs(*u, adj, &mut visited, &mut dfo);
        if(dist < minDistance){
            minDistance = dist;
        }
    }
    dfo[n] = cmp::min(minDistance + 1, dfo[n]);
    visited[n] = true;//visited is going to act as processed
    return dfo[n];
}

//calc distance from each corner and use max distance from each corner
fn bfs(start: usize, adj: &Vec<Vec<usize>>, mut dfo: &mut Vec<usize>, vertices: usize){
    let mut q: VecDeque<Cell> = VecDeque::new();
    
    q.push_back(Cell{
        n: start,
        dist: 0,
    });
    let mut dist = 0;
    let mut visited = vec![false; vertices]; 
    let mut currDfo = vec![0; vertices]; //currentdistance from outside
    while let Some(c) = q.pop_front(){
        if(visited[c.n]){
            continue;
        }
        visited[c.n] = true;
        for u in &adj[c.n]{
            currDfo[*u] = c.dist + 1;
            q.push_back(Cell{
                n: *u,
                dist: c.dist + 1,
            })
        }
    }
    //update global dfo to find max min distance from outside
    for i in 0..dfo.len(){
        if dfo[i] < currDfo[i]{
            dfo[i] = currDfo[i];
        }
    }

    
}

fn main() ->  Result<(), Box<dyn std::error::Error>> { //Result<(), std::num::ParseIntError>
    println!("Welcome to Day6 of AOC2026: ");
    io::stdout().flush()?; // Ensures the prompt prints before waiting for input
    let mut adj: Vec<Vec<usize>> = Vec::new();
    let mut input = String::new();
    let mut idhash: HashMap<usize, usize> = HashMap::new();
    let mut idhash_rev: HashMap<usize, usize> = HashMap::new();
    let mut vertices = 0;
    loop{
        input.clear();
        let bytes_read = io::stdin().read_line(&mut input)?;
        if bytes_read == 0{
            break;
        }
        let connect: Vec<&str> = input.split('-').collect();
        //println!("{connect:?}");
        let a: usize = connect[0].parse().unwrap();
        if !idhash.contains_key(&a){
            idhash.insert(a, vertices);
            idhash_rev.insert(vertices, a);
            vertices += 1; 
            adj.push(Vec::new()); // for the next vertex
        }
        let to: Vec<usize> = connect[1].split(',').map(|s| s.trim().parse::<usize>()).collect::<Result<Vec<usize>, _>>()?;
        let ahashed: usize = idhash.get(&a).copied().expect("a was inserted above");
        for b in to{
            if !idhash.contains_key(&b){
                idhash.insert(b, vertices);
                idhash_rev.insert(vertices, b);
                vertices += 1; 
                adj.push(Vec::new()); //for the vertex
            }
            let bhashed: usize = idhash.get(&b).copied().expect("b was inserted above");
            adj[ahashed].push(bhashed);
            adj[bhashed].push(ahashed);

        }




    }
    //println!("{adj:?}");
    println!("{adj:?}");
    let mut visited = vec![false; vertices]; 
    let mut dfo = vec![0; vertices]; //distance from outside
    //dfs(0, &adj, &mut visited, &mut dfo);
    for node in 0..vertices{
        if adj[node].len() == 2{ //outside node
            bfs(node, &adj, &mut dfo, vertices);
            //return dfo[n];
        }
    }
    let mut maxNode = 0;
    for node in 0..vertices{
        println!("node: {node} has {}", dfo[node]);
        if dfo[node] < dfo[maxNode]{
            maxNode = node;
        }
    }
    let ans = idhash_rev.get(&maxNode).copied().expect("max node is real");
    println!("{ans}");
    Ok(())
}
