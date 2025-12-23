use std::{
    collections::HashSet, error::Error, fs::File, io::Read, ops::RangeInclusive, path::Path,
};

#[derive(Ord, PartialEq, PartialOrd, Eq, Copy, Clone, Debug)]
struct Point {
    y: i64,
    x: i64,
}

impl Point {
    fn rect_size(&self, other: &Point) -> i64 {
        ((self.x - other.x).abs() + 1) * ((self.y - other.y).abs() + 1)
    }

    fn x_range(&self, other: &Point) -> RangeInclusive<i64> {
        if self.x < other.x {
            self.x..=other.x
        } else {
            other.x..=self.x
        }
    }

    fn y_range(&self, other: &Point) -> RangeInclusive<i64> {
        if self.y < other.y {
            self.y..=other.y
        } else {
            other.y..=self.y
        }
    }
}

#[derive(Copy, Clone, Debug)]
struct Edge {
    p1: Point,
    p2: Point,
    s_bend: bool,
}

impl Edge {
    fn new(p1: Point, p2: Point) -> Self {
        let s_bend = false;
        if p1.x == p2.x {
            if p1.y < p2.y {
                Self { p1, p2, s_bend }
            } else {
                Self {
                    p2: p1,
                    p1: p2,
                    s_bend,
                }
            }
        } else {
            assert_eq!(p1.y, p2.y);
            if p1.x < p2.x {
                Self { p1, p2, s_bend }
            } else {
                Self {
                    p2: p1,
                    p1: p2,
                    s_bend,
                }
            }
        }
    }

    fn set_bend(&mut self, before: Edge, after: Edge) {
        self.s_bend = if self.p1.y == self.p2.y {
            before.p1.y == after.p2.y || before.p2.y == after.p1.y
        } else {
            before.p1.x == after.p2.x || before.p2.x == after.p1.x
        }
    }

    fn on(&self, x: i64, y: i64) -> bool {
        if self.p1.x == self.p2.x {
            self.p1.x == x && self.p1.y <= y && y <= self.p2.y
        } else {
            self.p1.y == y && self.p1.x <= x && x <= self.p2.x
        }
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
        if let [x, y] = l
            .split(",")
            .map(|a| a.parse())
            .flatten()
            .collect::<Vec<i64>>()
            .as_slice()
        {
            points.push(Point { x: *x, y: *y });
        } else {
            return Err("Cannot parse line".into());
        }
    }

    let mut sizes: Vec<(i64, Point, Point)> = points
        .iter()
        .flat_map(|p1| points.iter().map(|p2| (p1.rect_size(p2), *p1, *p2)))
        .filter(|(size, p1, p2)| *size != 0 && p1 < p2)
        .collect();
    sizes.sort_by_key(|size| *size);
    let (biggest, _, _) = sizes.last().unwrap();
    println!("Biggest rect: {}", biggest);

    let unique_nums: HashSet<i64> = HashSet::from_iter(points.iter().map(|p| [p.x, p.y]).flatten());
    let mut unique_nums: Vec<i64> = unique_nums.into_iter().collect();
    unique_nums.sort();

    let points: Vec<Point> = points
        .iter()
        .map(|p| Point {
            x: unique_nums.binary_search(&p.x).unwrap() as i64,
            y: unique_nums.binary_search(&p.y).unwrap() as i64,
        })
        .collect();
    let mut new_sizes: Vec<(i64, Point, Point)> = points
        .iter()
        .flat_map(|p1| points.iter().map(|p2| (p1.rect_size(p2), *p1, *p2)))
        .filter(|(size, p1, p2)| *size != 0 && p1 < p2)
        .collect();
    new_sizes.sort_by_key(|size| *size);

    let mut edges: Vec<Edge> = points
        .iter()
        .zip(points.iter().skip(1))
        .map(|(p1, p2)| Edge::new(*p1, *p2))
        .collect();
    edges.push(Edge::new(points[0], *points.last().unwrap()));
    for i in 1..edges.len() - 1 {
        let before = edges[i - 1];
        let after = edges[i + 1];
        edges[i].set_bend(before, after);
    }
    {
        let before = *edges.last().unwrap();
        let after = edges[1];
        edges[0].set_bend(before, after);
    }
    {
        let l = edges.len();
        let before = edges[l - 2];
        let after = edges[0];
        edges[l - 1].set_bend(before, after);
    }
    println!("points {:?}", points);

    for (i, (size, p1, p2)) in new_sizes.iter().enumerate().rev() {
        println!("Checking...! {:?} {:?} {}", p1, p2, size);
        let possible_edges: Vec<Edge> = edges
            .iter()
            .filter(|e| {
                if e.p1.x != e.p2.x {
                    return false;
                }
                let (min1, max1) = (e.p1.y, e.p2.y);
                let (min2, max2) = (p1.y, p2.y);
                //println!("{} {} min2 max2 {} {}", min1, max1, min2, max2);
                !(max1 < min2 || max2 < min1)
            })
            .map(|e| *e)
            .collect();
        //println!("POSSIBLE edges: {:?}", possible_edges);
        let mut fail = false;
        'outer: for x in p1.x_range(p2) {
            let x_possible_edges: Vec<&Edge> =
                possible_edges.iter().filter(|e| e.p1.x <= x).collect();
            //println!("x possible edges: {:?}", x_possible_edges);
            /*println!(
                "x possible edges: {} {}",
                x_possible_edges.len(),
                possible_edges.len()
            );*/
            for y in p1.y_range(p2) {
                let on_edges = edges.iter().filter(|e| e.on(x, y)).count();
                if on_edges != 0 {
                    continue;
                }
                let crossed_edges = x_possible_edges
                    .iter()
                    .filter(|e| e.p1.y <= y && e.p2.y >= y)
                    .collect::<Vec<_>>(); // TODO : Turn to count?
                let horizontal_edges: Vec<_> = edges
                    .iter()
                    .filter(|e| e.s_bend && e.p1.y == e.p2.y && e.p1.y == y && e.p1.x <= x)
                    .collect();
                if (crossed_edges.len() + horizontal_edges.len()) % 2 == 0 {
                    /*println!(
                        "{} {} CANNOT BE IN THIS SHAPE \n crossed {:?}\nhorizontal: {:?}",
                        unique_nums[x as usize],
                        unique_nums[y as usize],
                        crossed_edges,
                        horizontal_edges
                    );*/
                    fail = true;
                    break 'outer;
                }
            }
        }
        if !fail {
            let (s, _, _) = sizes[i];
            println!("Found one! {:?} {:?} {} {}", p1, p2, size, s);
            break;
        }
        //break;
    }

    return Ok(());
}
