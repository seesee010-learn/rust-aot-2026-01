use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::io::BufRead;
use std::io::BufReader;

trait AdditionalHashFunc {
    fn add_to_hashmap(&mut self, input: &Vec<i32>);
    fn top_n_by_count(&mut self, count: usize) -> Vec<(i32, i32)>;
}
impl AdditionalHashFunc for HashMap<i32, i32> {
    fn add_to_hashmap(&mut self, input: &Vec<i32>) {
        for i in 0..input.len() {
            if let Some(v) = self.get(&input[i]) {
                self.insert(input[i], *v + 1);
            } else {
                self.insert(input[i], 1);
            }
        }
    }

    fn top_n_by_count(&mut self, count: usize) -> Vec<(i32, i32)> {
        let mut v: Vec<(i32, i32)> = self.iter().map(|(&k, &v)| (k, v)).collect();
        v.sort_by(|a, b| a.1.cmp(&b.1));
        v.truncate(count);
        return v;
    }
}

fn parse_to_i32(input: impl std::io::Read) -> Result<Vec<i32>, String> {
    let reader = BufReader::new(input);
    let mut vec: Vec<i32> = Vec::new();

    for line in reader.lines() {
        let line = line.expect("Could not read a line!");
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let num: i32 = line.parse::<i32>().expect("Could not parse the line!");
        vec.push(num);
    }
    Ok(vec)
}

fn main() -> io::Result<()> {
    let file = File::open("/home/seesee010/devo/rust-aot-2026-01/input.txt")
        .expect("Could not find the required file!");
    let vec: Vec<i32> = parse_to_i32(file).expect("Error");

    let mut map: HashMap<i32, i32> = HashMap::new();
    map.add_to_hashmap(&vec);

    // search the 3 largest
    let v = map.top_n_by_count(3);

    println!("{:?}", v[0].0 * v[1].0 * v[2].0);
    Ok(())
}
