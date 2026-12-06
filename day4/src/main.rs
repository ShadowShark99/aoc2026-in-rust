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

fn main() -> io::Result<()> {
    println!("Welcome to Day4 of AOC2026: ");
    io::stdout().flush()?; // Ensures the prompt prints before waiting for input
    
    let mut input = String::new();
    let mut giantInput = String::new();
    let mut ans = 0;
    loop{
        input.clear();
        let bytes_read = io::stdin().read_line(&mut input)?;
        if bytes_read == 0{
            break;
        }
        //always start at the first real character... i lied you can't do that
        // let mut offset = 0;
        // while <u8 as TryInto<char>>::try_into(input.as_bytes()[offset]).unwrap() == '?'{
        //     offset += 1;
        // }
        // let input2 = &input[offset..]; //input2 is input offset to first working char
        // if input2.len() == 0{
        //     ans += 1;
        //     continue;
        // }

        let inputTrim = input.trim();
        giantInput.push_str(inputTrim.clone());
        let input2 = inputTrim.as_bytes();
        //giantInput.push_str(input2);
        let n = input2.len();
        //println!("{n}");

        //for each char,  track posible cha.. itn eeds to produce substring (0, i-1) before i
        //let mut barcode = String::new(); //max length of input2
        //let mut printed = String::new();

        //Sorted queue of characters and their position...
        
        for bcL in 0..input2.len(){
            let bcLength = bcL + 1;
            //println!("bcLength: {bcLength}");
            //let mut found = false;
            //matched array
            let mut matched = vec![0; input2.len()]; //is it matched
            for bci in 0..bcLength{ 
                //find the one that first fits modulo
                let mut c = b'?';
                for i in 0..input2.len(){ // find the bci char
                    if(input2[i] != b'?'){
                        if(i % bcLength == bci){ //choose it

                            //barcode.push(input2[i]);
                            c = input2[i];
                            break;
                        }
                    }
                }
                // run it with match
                let mut i = bci;
                while i < input2.len(){ //rgbrgbrgbr
                    if input2[i] == c || input2[i] == b'?'{
                        matched[i] = 1;
                        //println!("{matched:?}");
                    }
                    i+= bcLength;
                }

                
            }
            if(input2.len() == matched.iter().sum()){//found minLength break twice
                ans += bcLength; 
                //found = true;
                break;
            }
            // let c: char = input2.as_bytes()[i].try_into().unwrap();
            // for newBCModulo in ((barcode.len() + 1)..input.len()){ //might need to change input.len to +1
            //     if i % newBCModulo == barcode.len(){
            //         barcode.push(b);
            //     }else{
            //         barcode.push('?'); //to be replaced later
            //     }
        }

            
            // if c != '?'{
            //     printed.push(c);
            //     //check if barcode is valid
            //     let b: char = barcode.as_bytes()[i % barcode.len()].try_into().unwrap();
            //     if c != b{ //generate new barcode
            //         //iterate through possible modulos
                    
            //         // the problem is i have to remake greedy barcode if new info is given: eg r??g?b
            //     }

            // }else{
            //     let b: char = barcode.as_bytes()[i % barcode.len()].try_into().unwrap();
            //     printed.push(b);
            // }
    }
    println!("{ans}");

    //fat string
    let giantInput2 = giantInput.as_bytes();
    for bcL in 0..giantInput2.len(){
            
            let bcLength = bcL + 1;
            println!("bcLength: {bcLength}");
            //println!("bcLength: {bcLength}");
            //let mut found = false;
            //matched array
            let mut matched = vec![0; giantInput2.len()]; //is it matched
            for bci in 0..bcLength{ 
                //find the one that first fits modulo
                let mut c = b'?';
                for i in 0..giantInput2.len(){ // find the bci char
                    if(giantInput2[i] != b'?'){
                        if(i % bcLength == bci){ //choose it

                            //barcode.push(giantInput2[i]);
                            c = giantInput2[i];
                            break;
                        }
                    }
                }
                // run it with match
                let mut i = bci;
                while i < giantInput2.len(){ //rgbrgbrgbr
                    if giantInput2[i] == c || giantInput2[i] == b'?'{
                        matched[i] = 1;
                        //println!("{matched:?}");
                    }
                    i+= bcLength;
                }

                
            }
            if(giantInput.len() == matched.iter().sum()){//found minLength break twice
                //ans += bcLength; 
                println!("{bcLength}");
                //found = true;
                break;
            }
            // let c: char = input2.as_bytes()[i].try_into().unwrap();
            // for newBCModulo in ((barcode.len() + 1)..input.len()){ //might need to change input.len to +1
            //     if i % newBCModulo == barcode.len(){
            //         barcode.push(b);
            //     }else{
            //         barcode.push('?'); //to be replaced later
            //     }
        }
        
    Ok(())
}
