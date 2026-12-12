//https://adventofcode.com/2026/day/3

use std::fmt::Display;
use std::{cmp::Ordering, collections::HashSet};
use std::{fs::File, io::{BufRead, BufReader}};

pub fn do_part1() -> anyhow::Result<i64> {
    println!("Day 3:");
    
    let mut input_file = std::env::current_dir()?;
    input_file.push("input\\day3.txt");

    println!("Reading input from {}", input_file.display());

    let file = File::open(input_file)?;
    let reader = BufReader::new(file);
    let mut vertices: Vec<Vertex> = vec![];
    let mut width = 0;
    let mut height = 0;

    for (y, line) in reader.lines().enumerate() {
        let line = line?;
        for (x, chr) in line.chars().enumerate() {
            if y == 0 {
                width += 1;
            }

            if chr == '#' {
                vertices.push(Vertex { x, y })
            }
        }
        height += 1;
    }

    let squares = find_squares(&vertices, width, height);

    Ok(squares.len() as i64)
}

pub fn do_part2() -> anyhow::Result<i64> {
    println!("Day 3:");
    
    let mut input_file = std::env::current_dir()?;
    input_file.push("input\\day3.txt");

    println!("Reading input from {}", input_file.display());
    
    let file = File::open(input_file)?;
    let reader = BufReader::new(file);
    let mut vertices: Vec<Vertex> = vec![];
    let mut width = 0;
    let mut height = 0;

    for (y, line) in reader.lines().enumerate() {
        let line = line?;
        for (x, chr) in line.chars().enumerate() {
            if y == 0 {
                width += 1;
            }

            if chr == '#' {
                vertices.push(Vertex { x, y })
            }
        }
        height += 1;
    }

    let squares = find_rotated_squares(&vertices, width, height);

    Ok(squares.len() as i64)
}

#[derive(Debug, PartialEq, Eq, Copy, Clone, Hash)]
struct Vertex {
    x: usize,
    y: usize,
}

impl Into<VertexI32> for Vertex {
    fn into(self) -> VertexI32 {
        VertexI32 { x: self.x as i32, y: self.y as i32 }   
    }
}

impl Display for Vertex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
struct VertexI32 {
    x: i32,
    y: i32,
}

impl Into<Vertex> for VertexI32 {
    fn into(self) -> Vertex {
        Vertex { x: self.x as usize, y: self.y as usize }   
    }
}

impl Display for VertexI32 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Ord for Vertex {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        //Order of vertices is prioritised from top to bottom vertically and then left to right horizontally if on same vertical plane
        if self.y == other.y {
            return self.x.cmp(&other.x)
        } else {
            return self.y.cmp(&other.y)
        }
    }
}

impl PartialOrd for Vertex {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        return Some(self.cmp(&other))
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct Square {
    top_left: Vertex,
    bottom_right: Vertex,
    size: usize,
}

impl Ord for Square {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.top_left.cmp(&other.top_left) == Ordering::Equal {
            if self.bottom_right.cmp(&other.bottom_right) == Ordering::Equal {
                return self.size.cmp(&other.size)
            } else {
                return self.bottom_right.cmp(&other.bottom_right)
            }
        } else {
            return self.top_left.cmp(&other.top_left)
        }
    }
}

impl PartialOrd for Square {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        return Some(self.cmp(&other))
    }
}

fn find_squares(vertices: &Vec<Vertex>, max_width: usize, max_height: usize) -> Vec<Square> {
    let mut cols: Vec<HashSet<usize>> = vec![];
    let mut rows: Vec<HashSet<usize>> = vec![];

    for _ in 0..max_width {
        cols.push(HashSet::new());
    }

    for _ in 0..max_height {
        rows.push(HashSet::new());
    }

    //Map vertices into column and row hashsets for fast lookup
    map_vertices(vertices, &mut cols, &mut rows);

    //Sort vertices, search left to right, top to bottom
    let mut sorted: Vec<Vertex> = vertices.iter().copied().collect();
    sorted.sort();

    let mut squares: Vec<Square> = vec![];

    //Iterate through vertices, treating each as the top-left corner of the square
    for top_left in sorted {
        //Skip any points on the right or bottom edge as these cannot be the start of a square
        if top_left.x == max_width - 1 || top_left.y == max_height - 1 {
            continue;
        }

        //Search this row for other points looking for the right corner
        for other_corner_x in rows[top_left.y].iter().filter(|x| **x > top_left.x) {
            let size = *other_corner_x - top_left.x;

            let bottom_left = Vertex { x: top_left.x, y: top_left.y + size };
            let bottom_right = Vertex { x: *other_corner_x, y: bottom_left.y };

            //Bounds check
            if bottom_left.y < max_height && bottom_right.x < max_width {
                if rows[bottom_left.y].contains(&bottom_left.x) 
                && rows[bottom_left.y].contains(&bottom_right.x) {
                    squares.push(Square { top_left, bottom_right, size: size+1});
                }
            }
        }
    }

    squares
}

fn map_vertices(vertices: &Vec<Vertex>, cols: &mut Vec<HashSet<usize>>, rows: &mut Vec<HashSet<usize>>) {
    for vertex in vertices {
        cols[vertex.x as usize].insert(vertex.y);
        rows[vertex.y as usize].insert(vertex.x);
    }
}

fn find_rotated_squares(vertices: &Vec<Vertex>, max_width: usize, max_height: usize) -> Vec<Square> {
    let mut cols: Vec<HashSet<usize>> = vec![];
    let mut rows: Vec<HashSet<usize>> = vec![];

    for _ in 0..max_width {
        cols.push(HashSet::new());
    }

    for _ in 0..max_height {
        rows.push(HashSet::new());
    }

    //Map vertices into column and row hashsets for fast lookup
    map_vertices(vertices, &mut cols, &mut rows);

    let mut squares: HashSet<Square> = HashSet::new();

    for (i, v1) in vertices.iter().enumerate() {
        for v2 in vertices.iter().skip(i + 1) {
            /* Note: the origin (0,0) of the coordinate system is top-left, increase numbers are towards bottom-right
                v1--v2
                |    |
                v3--v4
            */

            //Ensure v1 is left of v2
            if v2.x <= v1.x {
                continue;
            } 

            //Calculate v3 and v4
            let diff = VertexI32 { x: v2.x as i32 - v1.x as i32, y: v2.y as i32 - v1.y as i32 };
            let v3;
            let v4;

            if v2.y > v1.y {
                //v2 is below v1 so rotation is clockwise
                v3 = VertexI32 { x: v1.x as i32 - diff.y, y: v1.y as i32 + diff.x };
                v4 = VertexI32 { x: v3.x + diff.x, y: v3.y + diff.y };
            } else if v2.y < v1.y {
                //v2 is above v1 so rotation is counter-clockwise
                v3 = VertexI32 { x: v1.x as i32 + diff.y, y: v1.y as i32 + diff.x.abs() };
                v4 = VertexI32 { x: v3.x + diff.x.abs(), y: v3.y -diff.y };
            } else {
                //No rotation
                v3 = VertexI32 { x: v1.x as i32, y: v1.y as i32 + diff.x };
                v4 = VertexI32 { x: v3.x + diff.x, y: v3.y };
            }

            //Bounds check
            if v3.x < 0 || v3.y < 0
            || v4.x < 0 || v4.y < 0
            || v3.x >= max_width as i32 || v4.x >= max_width as i32
            || v3.y >= max_height as i32 || v4.y >= max_height as i32 {
                continue;
            }

            //Do v3 and v4 exist?
            let v3: Vertex = v3.into();
            let v4: Vertex = v4.into();

            if rows[v3.y].contains(&v3.x) && rows[v4.y].contains(&v4.x) {
                squares.insert(Square { top_left: v1.clone(), bottom_right: v4.clone(), size: diff.x.max(diff.y) as usize });
            }
        }
    }

    squares.into_iter().collect()
}

#[test]
fn vertex_ordering_test() {
    let mut vertices = vec![
        Vertex { x: 4, y: 4},
        Vertex { x: 1, y: 2},        
        Vertex { x: 0, y: 4},
        Vertex { x: 0, y: 0},
        Vertex { x: 4, y: 0},
        
    ];

    vertices.sort();

    assert_eq!(Vertex { x: 0, y: 0}, vertices[0]);
    assert_eq!(Vertex { x: 4, y: 0}, vertices[1]);
    assert_eq!(Vertex { x: 1, y: 2}, vertices[2]);
    assert_eq!(Vertex { x: 0, y: 4}, vertices[3]);
    assert_eq!(Vertex { x: 4, y: 4}, vertices[4]);
}

#[test]
fn part1_test_1() {
    let vertices = vec![
        Vertex { x: 0, y: 0},
        Vertex { x: 4, y: 0},
        Vertex { x: 0, y: 4},
        Vertex { x: 4, y: 4},
    ];

    let squares = find_squares(&vertices, 5, 5);
    assert_eq!(1, squares.len());
    assert_eq!(Square { top_left: Vertex { x:0, y: 0 }, bottom_right: Vertex { x: 4, y: 4}, size: 5 }, squares[0]);
}

#[test]
fn part1_test_2() {
    let vertices = vec![
        Vertex { x: 1, y: 0},
        Vertex { x: 4, y: 0},
        Vertex { x: 1, y: 3},
        Vertex { x: 4, y: 3},
    ];

    let squares = find_squares(&vertices, 5, 5);
    assert_eq!(1, squares.len());
    assert_eq!(Square { top_left: Vertex { x:1, y: 0 }, bottom_right: Vertex { x: 4, y: 3}, size: 4 }, squares[0]);
}

#[test]
fn part1_test_3() {
    let vertices = vec![
        Vertex { x: 0, y: 0},
        Vertex { x: 2, y: 0},
        Vertex { x: 3, y: 0},
        Vertex { x: 4, y: 0},
        Vertex { x: 1, y: 1},
        Vertex { x: 2, y: 1},
        Vertex { x: 4, y: 1},
        Vertex { x: 0, y: 2},
        Vertex { x: 1, y: 2},
        Vertex { x: 3, y: 2},
        Vertex { x: 1, y: 3},
        Vertex { x: 3, y: 3},
        Vertex { x: 4, y: 2},
        Vertex { x: 1, y: 4},
        Vertex { x: 2, y: 4},
        Vertex { x: 4, y: 4},
    ];

    let squares = find_squares(&vertices, 5, 5);
    assert_eq!(1, squares.len());
    assert_eq!(Square { top_left: Vertex { x:1, y: 1 }, bottom_right: Vertex { x: 4, y: 4}, size: 4 }, squares[0]);
}

#[test]
fn part1_test_4() {
    let vertices = vec![
        Vertex { x: 0, y: 0},
        Vertex { x: 3, y: 0},
        Vertex { x: 0, y: 3},
        Vertex { x: 3, y: 3},
        Vertex { x: 1, y: 1},
        Vertex { x: 2, y: 1},
        Vertex { x: 1, y: 2},
        Vertex { x: 2, y: 2},
    ];

    let mut squares = find_squares(&vertices, 4, 4,);
    squares.sort();
    assert_eq!(2, squares.len());
    assert_eq!(Square { top_left: Vertex { x:0, y: 0 }, bottom_right: Vertex { x: 3, y: 3}, size: 4 }, squares[0]);
    assert_eq!(Square { top_left: Vertex { x:1, y: 1 }, bottom_right: Vertex { x: 2, y: 2}, size: 2 }, squares[1]);
}

#[test]
fn part1_test_5() {
    let vertices = vec![
        Vertex { x: 1, y: 0},
        Vertex { x: 2, y: 0},
        Vertex { x: 1, y: 1},
        Vertex { x: 2, y: 1},
        Vertex { x: 4, y: 1},
        Vertex { x: 0, y: 3},
        Vertex { x: 2, y: 3},
        Vertex { x: 3, y: 3},
        Vertex { x: 2, y: 4},
        Vertex { x: 3, y: 4},
    ];

    let mut squares = find_squares(&vertices, 5, 5);
    squares.sort();
    assert_eq!(2, squares.len());
    assert_eq!(Square { top_left: Vertex { x:1, y: 0 }, bottom_right: Vertex { x: 2, y: 1}, size: 2 }, squares[0]);
    assert_eq!(Square { top_left: Vertex { x:2, y: 3 }, bottom_right: Vertex { x: 3, y: 4}, size: 2 }, squares[1]);
}

#[test]
fn part1_test_6() {
    let vertices = vec![
        Vertex { x: 0, y: 0},
        Vertex { x: 2, y: 0},
        Vertex { x: 4, y: 0},

        Vertex { x: 0, y: 2},
        Vertex { x: 2, y: 2},
        Vertex { x: 4, y: 2},

        Vertex { x: 0, y: 4},
        Vertex { x: 2, y: 4},
        Vertex { x: 4, y: 4},
    ];

    let mut squares = find_squares(&vertices, 5, 5);
    squares.sort();
    assert_eq!(5, squares.len());
    assert_eq!(Square { top_left: Vertex { x:0, y: 0 }, bottom_right: Vertex { x: 2, y: 2}, size: 3 }, squares[0]);
    assert_eq!(Square { top_left: Vertex { x:0, y: 0 }, bottom_right: Vertex { x: 4, y: 4}, size: 5 }, squares[1]);
    assert_eq!(Square { top_left: Vertex { x:2, y: 0 }, bottom_right: Vertex { x: 4, y: 2}, size: 3 }, squares[2]);
    assert_eq!(Square { top_left: Vertex { x:0, y: 2 }, bottom_right: Vertex { x: 2, y: 4}, size: 3 }, squares[3]);
    assert_eq!(Square { top_left: Vertex { x:2, y: 2 }, bottom_right: Vertex { x: 4, y: 4}, size: 3 }, squares[4]);
}

#[test]
fn part1_test_7() {
    let vertices = vec![
        Vertex { x: 0, y: 0},
        Vertex { x: 1, y: 0},
        Vertex { x: 2, y: 0},
        Vertex { x: 3, y: 0},
        Vertex { x: 4, y: 0},

        Vertex { x: 0, y: 1},
        Vertex { x: 1, y: 1},
        Vertex { x: 2, y: 1},
        Vertex { x: 3, y: 1},
        Vertex { x: 4, y: 1},

        Vertex { x: 0, y: 2},
        Vertex { x: 1, y: 2},
        Vertex { x: 2, y: 2},
        Vertex { x: 3, y: 2},
        Vertex { x: 4, y: 2},

        Vertex { x: 0, y: 3},
        Vertex { x: 1, y: 3},
        Vertex { x: 2, y: 3},
        Vertex { x: 3, y: 3},
        Vertex { x: 4, y: 3},

        Vertex { x: 0, y: 4},
        Vertex { x: 1, y: 4},
        Vertex { x: 2, y: 4},
        Vertex { x: 3, y: 4},
        Vertex { x: 4, y: 4},
    ];

    let mut squares = find_squares(&vertices, 5, 5);
    squares.sort();
    assert_eq!(30, squares.len());
    assert_eq!(Square { top_left: Vertex { x:0, y: 0 }, bottom_right: Vertex { x: 1, y: 1}, size: 2 }, squares[0]);
    assert_eq!(Square { top_left: Vertex { x:0, y: 0 }, bottom_right: Vertex { x: 2, y: 2}, size: 3 }, squares[1]);
    assert_eq!(Square { top_left: Vertex { x:0, y: 0 }, bottom_right: Vertex { x: 3, y: 3}, size: 4 }, squares[2]);
    assert_eq!(Square { top_left: Vertex { x:0, y: 0 }, bottom_right: Vertex { x: 4, y: 4}, size: 5 }, squares[3]);
    assert_eq!(Square { top_left: Vertex { x:1, y: 0 }, bottom_right: Vertex { x: 2, y: 1}, size: 2 }, squares[4]);
    assert_eq!(Square { top_left: Vertex { x:1, y: 0 }, bottom_right: Vertex { x: 3, y: 2}, size: 3 }, squares[5]);
    assert_eq!(Square { top_left: Vertex { x:1, y: 0 }, bottom_right: Vertex { x: 4, y: 3}, size: 4 }, squares[6]);
    assert_eq!(Square { top_left: Vertex { x:2, y: 0 }, bottom_right: Vertex { x: 3, y: 1}, size: 2 }, squares[7]);
    assert_eq!(Square { top_left: Vertex { x:2, y: 0 }, bottom_right: Vertex { x: 4, y: 2}, size: 3 }, squares[8]);
    assert_eq!(Square { top_left: Vertex { x:3, y: 0 }, bottom_right: Vertex { x: 4, y: 1}, size: 2 }, squares[9]);

    assert_eq!(Square { top_left: Vertex { x:0, y: 1 }, bottom_right: Vertex { x: 1, y: 2}, size: 2 }, squares[10]);
    assert_eq!(Square { top_left: Vertex { x:0, y: 1 }, bottom_right: Vertex { x: 2, y: 3}, size: 3 }, squares[11]);
    assert_eq!(Square { top_left: Vertex { x:0, y: 1 }, bottom_right: Vertex { x: 3, y: 4}, size: 4 }, squares[12]);
    assert_eq!(Square { top_left: Vertex { x:1, y: 1 }, bottom_right: Vertex { x: 2, y: 2}, size: 2 }, squares[13]);
    assert_eq!(Square { top_left: Vertex { x:1, y: 1 }, bottom_right: Vertex { x: 3, y: 3}, size: 3 }, squares[14]);
    assert_eq!(Square { top_left: Vertex { x:1, y: 1 }, bottom_right: Vertex { x: 4, y: 4}, size: 4 }, squares[15]);
    assert_eq!(Square { top_left: Vertex { x:2, y: 1 }, bottom_right: Vertex { x: 3, y: 2}, size: 2 }, squares[16]);
    assert_eq!(Square { top_left: Vertex { x:2, y: 1 }, bottom_right: Vertex { x: 4, y: 3}, size: 3 }, squares[17]);
    assert_eq!(Square { top_left: Vertex { x:3, y: 1 }, bottom_right: Vertex { x: 4, y: 2}, size: 2 }, squares[18]);

    assert_eq!(Square { top_left: Vertex { x:0, y: 2 }, bottom_right: Vertex { x: 1, y: 3}, size: 2 }, squares[19]);
    assert_eq!(Square { top_left: Vertex { x:0, y: 2 }, bottom_right: Vertex { x: 2, y: 4}, size: 3 }, squares[20]);
    assert_eq!(Square { top_left: Vertex { x:1, y: 2 }, bottom_right: Vertex { x: 2, y: 3}, size: 2 }, squares[21]);
    assert_eq!(Square { top_left: Vertex { x:1, y: 2 }, bottom_right: Vertex { x: 3, y: 4}, size: 3 }, squares[22]);
    assert_eq!(Square { top_left: Vertex { x:2, y: 2 }, bottom_right: Vertex { x: 3, y: 3}, size: 2 }, squares[23]);
    assert_eq!(Square { top_left: Vertex { x:2, y: 2 }, bottom_right: Vertex { x: 4, y: 4}, size: 3 }, squares[24]);
    assert_eq!(Square { top_left: Vertex { x:3, y: 2 }, bottom_right: Vertex { x: 4, y: 3}, size: 2 }, squares[25]);

    assert_eq!(Square { top_left: Vertex { x:0, y: 3 }, bottom_right: Vertex { x: 1, y: 4}, size: 2 }, squares[26]);
    assert_eq!(Square { top_left: Vertex { x:1, y: 3 }, bottom_right: Vertex { x: 2, y: 4}, size: 2 }, squares[27]);
    assert_eq!(Square { top_left: Vertex { x:2, y: 3 }, bottom_right: Vertex { x: 3, y: 4}, size: 2 }, squares[28]);
    assert_eq!(Square { top_left: Vertex { x:3, y: 3 }, bottom_right: Vertex { x: 4, y: 4}, size: 2 }, squares[29]);
}

#[test]
fn part2_test_1() {
    let vertices = vec![
        Vertex { x: 0, y: 0},
        Vertex { x: 4, y: 0},
        Vertex { x: 0, y: 4},
        Vertex { x: 4, y: 4},
    ];

    let squares = find_rotated_squares(&vertices, 5, 5);
    assert_eq!(1, squares.len());
    assert_eq!(Square { top_left: Vertex { x:0, y: 0 }, bottom_right: Vertex { x: 4, y: 4}, size: 4 }, squares[0]);
}

#[test]
fn part2_test_2() {
    let vertices = vec![
        Vertex { x: 1, y: 0},
        Vertex { x: 4, y: 0},
        Vertex { x: 1, y: 3},
        Vertex { x: 4, y: 3},
    ];

    let squares = find_rotated_squares(&vertices, 5, 5);
    assert_eq!(1, squares.len());
    assert_eq!(Square { top_left: Vertex { x:1, y: 0 }, bottom_right: Vertex { x: 4, y: 3}, size: 3 }, squares[0]);
}

#[test]
fn part2_test_3() {
    let vertices = vec![
        Vertex { x: 0, y: 0},
        Vertex { x: 2, y: 0},
        Vertex { x: 3, y: 0},
        Vertex { x: 4, y: 0},
        Vertex { x: 1, y: 1},
        Vertex { x: 2, y: 1},
        Vertex { x: 4, y: 1},
        Vertex { x: 0, y: 2},
        Vertex { x: 1, y: 2},
        Vertex { x: 3, y: 2},
        Vertex { x: 1, y: 3},
        Vertex { x: 3, y: 3},
        Vertex { x: 4, y: 2},
        Vertex { x: 1, y: 4},
        Vertex { x: 2, y: 4},
        Vertex { x: 4, y: 4},
    ];

    /*
    #.###
    .##.#
    ##.##
    .#.#.
    .##.#
     */

    let mut squares = find_rotated_squares(&vertices, 5, 5);
    squares.sort();
    assert_eq!(5, squares.len());
    assert_eq!(Square { top_left: Vertex { x:2, y: 0 }, bottom_right: Vertex { x: 3, y: 3}, size: 2 }, squares[0]);
    assert_eq!(Square { top_left: Vertex { x:2, y: 0 }, bottom_right: Vertex { x: 2, y: 4}, size: 2 }, squares[1]);
    assert_eq!(Square { top_left: Vertex { x:3, y: 0 }, bottom_right: Vertex { x: 3, y: 2}, size: 1 }, squares[2]);
    assert_eq!(Square { top_left: Vertex { x:1, y: 1 }, bottom_right: Vertex { x: 4, y: 4}, size: 3 }, squares[3]);
    assert_eq!(Square { top_left: Vertex { x:2, y: 1 }, bottom_right: Vertex { x: 1, y: 4}, size: 2 }, squares[4]);
    
}

#[test]
fn part2_test_4() {
    let vertices = vec![
        Vertex { x: 0, y: 0},
        Vertex { x: 3, y: 0},
        Vertex { x: 0, y: 3},
        Vertex { x: 3, y: 3},
        Vertex { x: 1, y: 1},
        Vertex { x: 2, y: 1},
        Vertex { x: 1, y: 2},
        Vertex { x: 2, y: 2},
    ];

    /*
    #..#
    .##.
    .##.
    #..#
     */

    let mut squares = find_rotated_squares(&vertices, 4, 4,);
    squares.sort();
    assert_eq!(2, squares.len());
    assert_eq!(Square { top_left: Vertex { x:0, y: 0 }, bottom_right: Vertex { x: 3, y: 3}, size: 3 }, squares[0]);
    assert_eq!(Square { top_left: Vertex { x:1, y: 1 }, bottom_right: Vertex { x: 2, y: 2}, size: 1 }, squares[1]);
}

#[test]
fn part2_test_5() {
    let vertices = vec![
        Vertex { x: 1, y: 0},
        Vertex { x: 2, y: 0},
        Vertex { x: 1, y: 1},
        Vertex { x: 2, y: 1},
        Vertex { x: 4, y: 1},
        Vertex { x: 0, y: 3},
        Vertex { x: 2, y: 3},
        Vertex { x: 3, y: 3},
        Vertex { x: 2, y: 4},
        Vertex { x: 3, y: 4},
    ];

    /*
    .##..
    .##.#
    #.##.
    ..##.
    .....
     */

    let mut squares = find_rotated_squares(&vertices, 5, 5);
    squares.sort();
    assert_eq!(3, squares.len());
    assert_eq!(Square { top_left: Vertex { x:1, y: 0 }, bottom_right: Vertex { x: 2, y: 1}, size: 1 }, squares[0]);
    assert_eq!(Square { top_left: Vertex { x:1, y: 0 }, bottom_right: Vertex { x: 3, y: 4}, size: 3 }, squares[1]);
    assert_eq!(Square { top_left: Vertex { x:2, y: 3 }, bottom_right: Vertex { x: 3, y: 4}, size: 1 }, squares[2]);
}

#[test]
fn part2_test_6() {
    let vertices = vec![
        Vertex { x: 0, y: 0},
        Vertex { x: 2, y: 0},
        Vertex { x: 4, y: 0},

        Vertex { x: 0, y: 2},
        Vertex { x: 2, y: 2},
        Vertex { x: 4, y: 2},

        Vertex { x: 0, y: 4},
        Vertex { x: 2, y: 4},
        Vertex { x: 4, y: 4},
    ];

    /*
    X.X.X
    .....
    X.X.X
    .....
    X.X.X
     */

    let mut squares = find_rotated_squares(&vertices, 5, 5);
    squares.sort();
    assert_eq!(6, squares.len());
    assert_eq!(Square { top_left: Vertex { x:0, y: 0 }, bottom_right: Vertex { x: 2, y: 2}, size: 2 }, squares[0]);
    assert_eq!(Square { top_left: Vertex { x:0, y: 0 }, bottom_right: Vertex { x: 4, y: 4}, size: 4 }, squares[1]);
    assert_eq!(Square { top_left: Vertex { x:2, y: 0 }, bottom_right: Vertex { x: 4, y: 2}, size: 2 }, squares[2]);
    assert_eq!(Square { top_left: Vertex { x:2, y: 0 }, bottom_right: Vertex { x: 2, y: 4}, size: 2 }, squares[3]);
    assert_eq!(Square { top_left: Vertex { x:0, y: 2 }, bottom_right: Vertex { x: 2, y: 4}, size: 2 }, squares[4]);
    assert_eq!(Square { top_left: Vertex { x:2, y: 2 }, bottom_right: Vertex { x: 4, y: 4}, size: 2 }, squares[5]);
}

#[test]
fn part2_test_7() {
    let vertices = vec![
        Vertex { x: 0, y: 0},
        Vertex { x: 1, y: 0},
        Vertex { x: 2, y: 0},
        Vertex { x: 3, y: 0},
        Vertex { x: 4, y: 0},
        Vertex { x: 5, y: 0},
        Vertex { x: 6, y: 0},

        Vertex { x: 0, y: 1},
        Vertex { x: 1, y: 1},
        Vertex { x: 2, y: 1},
        Vertex { x: 3, y: 1},
        Vertex { x: 4, y: 1},
        Vertex { x: 5, y: 1},
        Vertex { x: 6, y: 1},

        Vertex { x: 0, y: 2},
        Vertex { x: 1, y: 2},
        Vertex { x: 2, y: 2},
        Vertex { x: 3, y: 2},
        Vertex { x: 4, y: 2},
        Vertex { x: 5, y: 2},
        Vertex { x: 6, y: 2},

        Vertex { x: 0, y: 3},
        Vertex { x: 1, y: 3},
        Vertex { x: 2, y: 3},
        Vertex { x: 3, y: 3},
        Vertex { x: 4, y: 3},
        Vertex { x: 5, y: 3},
        Vertex { x: 6, y: 3},

        Vertex { x: 0, y: 4},
        Vertex { x: 1, y: 4},
        Vertex { x: 2, y: 4},
        Vertex { x: 3, y: 4},
        Vertex { x: 4, y: 4},
        Vertex { x: 5, y: 4},
        Vertex { x: 6, y: 4},

        Vertex { x: 0, y: 5},
        Vertex { x: 1, y: 5},
        Vertex { x: 2, y: 5},
        Vertex { x: 3, y: 5},
        Vertex { x: 4, y: 5},
        Vertex { x: 5, y: 5},
        Vertex { x: 6, y: 5},

        Vertex { x: 0, y: 6},
        Vertex { x: 1, y: 6},
        Vertex { x: 2, y: 6},
        Vertex { x: 3, y: 6},
        Vertex { x: 4, y: 6},
        Vertex { x: 5, y: 6},
        Vertex { x: 6, y: 6},
    ];

    /*
    #######
    #######
    #######
    #######
    #######
    #######
    #######
     */

    let mut squares = find_rotated_squares(&vertices, 7, 7);
    squares.sort();
    assert_eq!(196, squares.len());
}