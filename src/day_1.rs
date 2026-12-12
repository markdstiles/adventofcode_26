//https://adventofcode.com/2026/day/1

use std::collections::HashMap;
use std::{fs::File, io::{BufRead, BufReader}};

pub fn do_part1() -> anyhow::Result<i64> {
    println!("Day 1:");
    
    let mut input_file = std::env::current_dir()?;
    input_file.push("input\\day1.txt");

    println!("Reading input from {}", input_file.display());

    let file = File::open(input_file)?;
    let reader = BufReader::new(file);
    let mut ids: Vec<i16> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        ids.push(line.parse()?);
    }

    Ok(get_top3_total(&ids))
}

pub fn do_part2() -> anyhow::Result<i64> {
    println!("Day 1:");
    
    let mut input_file = std::env::current_dir()?;
    input_file.push("input\\day1.txt");

    println!("Reading input from {}", input_file.display());

    let file = File::open(input_file)?;
    let reader = BufReader::new(file);
    let mut ids: Vec<i16> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        ids.push(line.parse()?);
    }

    Ok(get_bottom3_total(&ids))
}

fn get_top3_total(id_list: &Vec<i16>) -> i64 {
    let mut id_count: HashMap<i16, i16> = HashMap::new();

    for id in id_list {
        id_count
            .entry(*id)
            .and_modify(|count| *count += 1)
            .or_insert(0);
    }

    let mut sorted: Vec<_> = id_count.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));
    let top3 = sorted.into_iter().map(|x| (*x.0) as i64).take(3);
    
    top3.product()
}

fn get_bottom3_total(id_list: &Vec<i16>) -> i64 {
    let mut id_count: HashMap<i16, i16> = HashMap::new();

    for id in id_list {
        id_count
            .entry(*id)
            .and_modify(|count| *count += 1)
            .or_insert(0);
    }

    let mut sorted: Vec<_> = id_count.iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(b.1));
    let top3 = sorted.into_iter().map(|x| (*x.0) as i64).take(3);
    
    top3.product()
}

#[test]
fn top3_total_test() {
    let ids: Vec<i16> = vec![
        57,
        57,
        55,
        57,
        76,
        78,
        57,
        45,
        43,
        78,
        43,
        76,
        43,
        78,
        57,
        45,
        57,
        76,
        43,
        43,
        76,
    ];

    assert_eq!(get_top3_total(&ids), 186276 as i64);
}

#[test]
fn bottom3_total_test() {
    let ids: Vec<i16> = vec![
        57,
        57,
        55,
        57,
        76,
        78,
        57,
        45,
        43,
        78,
        43,
        76,
        43,
        78,
        57,
        45,
        57,
        76,
        43,
        43,
        76,
    ];

    assert_eq!(get_bottom3_total(&ids), 193050 as i64);
}