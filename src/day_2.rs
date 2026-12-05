//https://adventofcode.com/2026/day/2

use std::{collections::HashMap, fs::File, io::{BufRead, BufReader}};

pub fn do_part1() -> anyhow::Result<i64> {
    println!("Day 2:");
    
    let mut input_file = std::env::current_dir()?;
    input_file.push("input\\day2.txt");

    println!("Reading input from {}", input_file.display());

    let file = File::open(input_file)?;
    let mut reader = BufReader::new(file);
    let mut input = String::new();
    reader.read_line(&mut input)?;

    Ok(get_total_distance(&input))
}

pub fn do_part2() -> anyhow::Result<i64> {
    println!("Day 2:");
    
    let mut input_file = std::env::current_dir()?;
    input_file.push("input\\day2.txt");

    println!("Reading input from {}", input_file.display());

    let file = File::open(input_file)?;
    let mut reader = BufReader::new(file);
    let mut input = String::new();
    reader.read_line(&mut input)?;

    Ok(get_part2_distance(&input))
}

fn get_total_distance(route: &String) -> i64 {
    calc_route_hop_lengths(route)
        .iter()
        .fold(0 as i64, | acc, x| acc + *x as i64)
}

fn get_distance(from: char, to: char) -> i8 {
    let max_len = 6;

    if from == to {
        return max_len
    }
    
    let mut lengths: HashMap<char, i8> = HashMap::new();
    lengths.insert('o', 1);
    lengths.insert('y', 2);
    lengths.insert('g', 3);
    lengths.insert('b', 4);
    lengths.insert('v', 5);
    lengths.insert('r', 6);

    let from_dist: i8 = *lengths.get(&from).unwrap();
    let to_dist: i8 = *lengths.get(&to).unwrap();

    if from_dist < to_dist {
        to_dist - from_dist
    } else {
        (max_len - from_dist) + to_dist
    }
}

fn calc_route_hop_lengths(route: &String) -> Vec<i8> {
    let mut lengths = vec![];
    
    let mut last_waypoint = 'r';
    for waypoint in route.chars() {
        lengths.push(get_distance(last_waypoint, waypoint));
        last_waypoint = waypoint;
    }

    return lengths
}

fn count_waypoints(route: &String) -> HashMap<char, i64> {
    let mut counts: HashMap<char, i64> = HashMap::new();
    counts.insert('o', 0);
    counts.insert('y', 0);
    counts.insert('g', 0);
    counts.insert('b', 0);
    counts.insert('v', 0);
    counts.insert('r', 0);

    for waypoint in route.chars() {
        counts.entry(waypoint).and_modify(|w| *w += 1);
    }

    counts
}

fn get_part2_distance(route: &String) -> i64 {
    let max_len = 6;
    let mut total_distance = 0;
    let waypoint_counts = count_waypoints(&route);
    let mut last_waypoint = 'r';

    total_distance = *waypoint_counts.get(&'r').unwrap() * max_len;

    let v_dist = *waypoint_counts.get(&'v').unwrap();
    if v_dist > 0 {
        total_distance += (v_dist - 1) * max_len;
        total_distance += get_distance(last_waypoint, 'v') as i64;
        last_waypoint = 'v';
    }

    let b_dist = *waypoint_counts.get(&'b').unwrap();
    if b_dist > 0 {
        total_distance += (b_dist - 1) * max_len;
        total_distance += get_distance(last_waypoint, 'b') as i64;
        last_waypoint = 'b';
    }

    let g_dist = *waypoint_counts.get(&'g').unwrap();
    if g_dist > 0 {
        total_distance += (g_dist - 1) * max_len;
        total_distance += get_distance(last_waypoint, 'g') as i64;
        last_waypoint = 'g';
    }
    
    let y_dist = *waypoint_counts.get(&'y').unwrap();
    if y_dist > 0 {
        total_distance += (y_dist - 1) * max_len;
        total_distance += get_distance(last_waypoint, 'y') as i64;
        last_waypoint = 'y';
    }

    let o_dist = *waypoint_counts.get(&'o').unwrap();
    if o_dist > 0 {
        total_distance += (o_dist - 1) * max_len;
        total_distance += get_distance(last_waypoint, 'o') as i64;
    }

    total_distance
}

#[test]
fn part1_test_1() {
    let input = String::from("obbvb");
    assert_eq!(16, get_total_distance(&input));
}

#[test]
fn part1_test_2() {
    let input = String::from("roygbv");
    assert_eq!(11, get_total_distance(&input));
}

#[test]
fn part1_test_3() {
    let input = String::from("vbgyor");
    assert_eq!(30, get_total_distance(&input));
}

#[test]
fn part1_test_4() {
    let input = String::from("vvvvvv");
    assert_eq!(35, get_total_distance(&input));
}

#[test]
fn part2_test_1() {
    let input = String::from("rybryb");
    assert_eq!(32, get_part2_distance(&input));
}

#[test]
fn part2_test_2() {
    let input = String::from("vrvbvg");
    assert_eq!(33, get_part2_distance(&input));
}

#[test]
fn part2_test_3() {
    let input = String::from("groovyyoyo");
    assert_eq!(55, get_part2_distance(&input));
}

#[test]
fn part2_test_4() {
    let input = String::from("roygbvroygbvroygbv");
    assert_eq!(103, get_part2_distance(&input));
}