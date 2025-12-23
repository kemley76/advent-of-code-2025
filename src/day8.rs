use std::{collections::HashSet, error::Error, fs::File, io::Read, path::Path};

#[derive(Debug, PartialEq, PartialOrd, Hash, Eq, Copy, Clone)]
struct Point {
    x: i64,
    y: i64,
    z: i64,
}

impl Point {
    fn dist2(&self, other: &Point) -> u64 {
        ((self.x - other.x).pow(2) + (self.y - other.y).pow(2) + (self.z - other.z).pow(2)) as u64
    }
}

#[derive(Clone, Debug)]
struct Partition {
    items: HashSet<Point>,
}

impl Partition {
    fn new(p1: Point, p2: Point) -> Self {
        Self {
            items: HashSet::from([p1, p2]),
        }
    }

    fn contains(&self, point: &Point) -> bool {
        self.items.contains(point)
    }

    fn combine(&mut self, other: &Partition) {
        self.items = self.items.union(&other.items).cloned().collect();
    }
}

#[allow(dead_code)]
pub fn solve(path: &Path) -> Result<(), Box<dyn Error>> {
    // Open and read file
    let mut file = File::open(path)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;

    let mut points: Vec<Point> = Vec::new();
    for l in s.lines() {
        if let [x, y, z] = l
            .split(",")
            .map(|a| a.parse())
            .flatten()
            .collect::<Vec<i64>>()
            .as_slice()
        {
            points.push(Point {
                x: *x,
                y: *y,
                z: *z,
            });
        } else {
            return Err("Cannot parse line".into());
        }
    }
    let mut distances: Vec<(Point, Point, u64)> = points
        .iter()
        .flat_map(|p1| {
            points
                .iter()
                .map(|p2| (p1.clone(), p2.clone(), p2.dist2(p1)))
        })
        .filter(|(p1, p2, dist)| *dist != 0 && p2 < p1)
        .collect();
    distances.sort_by_key(|(_p1, _p2, dist)| *dist);

    let mut partitions: Vec<Partition> = Vec::new();
    for (i, (p1, p2, _)) in distances.into_iter().enumerate() {
        if i == 1000 {
            partitions.sort_by_key(|p| p.items.len());
            let total = partitions
                .iter()
                .rev()
                .take(3)
                .fold(1, |acc: usize, p: &Partition| p.items.len() * acc);
            println!("Total {}", total);
        }

        let i1: Option<usize> = partitions.iter().position(|p| p.contains(&p1));
        let i2: Option<usize> = partitions.iter().position(|p| p.contains(&p2));
        let points_in: usize = partitions.iter().map(|p| p.items.len()).sum();
        let all_in = points_in == points.len();
        let works: bool = match (i1, i2) {
            (Some(a), Some(b)) if a != b && all_in && partitions.len() == 2 => true,
            (None, Some(_)) | (Some(_), None) if points_in == points.len() - 1 => true,
            _ => false,
        };
        if works {
            println!("X coord mult: {} * {} = {}", p1.x, p2.x, p1.x * p2.x);
            break;
        }

        match (i1, i2) {
            (Some(a), Some(b)) if a == b => continue,
            (Some(a), None) => {
                partitions[a].items.insert(p2);
            }
            (None, Some(b)) => {
                partitions[b].items.insert(p1);
            }
            (None, None) => {
                partitions.push(Partition::new(p1, p2));
            }
            (Some(a), Some(b)) if b > a => {
                let p = &partitions.remove(b);
                partitions[a].combine(p);
            }
            (Some(a), Some(b)) => {
                let p = &partitions.remove(a);
                partitions[b].combine(p);
            }
        }
    }
    //println!("Parts: {:?}", partitions);
    return Ok(());
}
