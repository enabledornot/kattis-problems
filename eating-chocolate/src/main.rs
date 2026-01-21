use std::io;
use std::io::Read;
use std::io::BufRead;

use std::collections::HashSet;
use std::hash::Hash;

#[derive(Debug)]
struct ToggleSet<T> {
    inner: HashSet<T>,
}

impl<T> ToggleSet<T>
where
    T: Eq + Hash + Clone,
{
    fn new() -> Self {
        Self {
            inner: HashSet::new(),
        }
    }

    fn insert(&mut self, value: T) -> bool {
        if self.inner.contains(&value) {
            self.inner.remove(&value);
            false
        } else {
            self.inner.insert(value);
            true
        }
    }

    fn contains(&self, value: &T) -> bool {
        self.inner.contains(value)
    }

    fn len(&self) -> usize {
        self.inner.len()
    }
    fn union(&mut self, other: &ToggleSet<T>) {
        for elem in &other.inner {
            self.insert(elem.clone());
        }
    }
}

fn pair_differences(set: &ToggleSet<i32>) -> i32 {
    let mut elems: Vec<i32> = set.inner.iter().copied().collect();
    elems.sort_by(|a, b| b.cmp(a));

    let mut tot = 0;

    for pair in elems.chunks(2) {
        // println!("{:?}",pair);
        if pair.len() == 2 {
            tot += pair[0] - pair[1];
        } else {
            tot += pair[0];
        }
    }
    return tot;
}


#[derive(Debug)]
struct Bar {
    width: i32,
    height: i32,
    count: i32,
    pieces: ToggleSet<i32>
}

impl Bar {
    fn new(line: &String) -> Self {
        let mut it = line.split_whitespace();
        let width = it.next().unwrap().parse().unwrap();
        let height = it.next().unwrap().parse().unwrap();
        let count = it.next().unwrap().parse().unwrap();
        Self {
            width: width,
            height: height,
            count: count,
            pieces: Bar::compute_pieces(width, height)
        }
    }
    fn compute_pieces(original_width: i32, original_height: i32) -> ToggleSet<i32> {
        let mut piece_count = ToggleSet::new();
        let mut max;
        let mut min;
        if original_width > original_height {
            max = original_width;
            min = original_height;
        }
        else {
            max = original_height;
            min = original_width;
        }
        while max != 1 || min != 1 {
            if max % 2 == 0 {
                max = max / 2;
                piece_count.insert(max*min);
            }
            else if min % 2 == 0 {
                min = min / 2;
                piece_count.insert(max*min);
            }
            else {
                piece_count.insert((max/2)*min);
                max = (max/2) + 1;
            }
            if min > max {
                let tmax = min;
                min = max;
                max = tmax;
            }
        }
        piece_count.insert(1);
        return piece_count;
    }
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    let n: usize = lines.next().unwrap().unwrap().trim().parse().expect("number");
    let mut bars = Vec::new();
    for _ in 0..n {
        // print!("reading\n");
        let line = lines.next().unwrap().unwrap();
        let new_bar = Bar::new(&line);
        if new_bar.count % 2 == 1 {
            bars.push(new_bar);
        }
    }
    let mut pieces = ToggleSet::new();
    for bar in bars.iter() {
        pieces.union(&bar.pieces);
    }
    let mut minDiff = pair_differences(&pieces);
    // println!("{}",minDiff);
    for bar in bars.iter() {
        pieces.union(&bar.pieces);
        let pmin = pair_differences(&pieces);
        // println!("{}",pmin);
        if pmin < minDiff {
            minDiff = pmin;
        }
        pieces.union(&bar.pieces);
    }
    println!("{}",minDiff);
}
