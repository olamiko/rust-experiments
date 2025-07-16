//! A simple crate to test the use of serde-json serialization.
use bson::{doc, Document};
use rand::{
    distr::{Distribution, StandardUniform},
    Rng,
};
use serde::{ser, Deserialize, Serialize};
use std::io::prelude::*;
use std::io::BufReader;
use std::{fs::File, io::SeekFrom};

/// Struct indicating a single movement of a chess piece indicating its direction and the number of squares moved
#[derive(Debug, Serialize, Deserialize)]
pub struct Move {
    number_of_squares: u16,
    direction: Direction,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Direction {
    NORTH,
    EAST,
    SOUTH,
    WEST,
}

impl Move {
    fn new(number_of_squares: u16, direction: Direction) -> Self {
        Move {
            number_of_squares,
            direction,
        }
    }
}

impl Distribution<Direction> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Direction {
        match rng.random_range(0..=2) {
            0 => Direction::NORTH,
            1 => Direction::SOUTH,
            2 => Direction::EAST,
            _ => Direction::WEST,
        }
    }
}

// Heavy use of unwrap()! No error handling due to its experimental nature
fn main() {
    // File serialization
    let file = File::create("serialized.txt").unwrap();
    for number in 0..5 {
        let direction: Direction = rand::random();
        let a = Move::new(number, direction);

        let bson_doc = bson::to_document(&a).unwrap();
        println!("(File) Serialized Movement parameters: {:?}", a);
        bson_doc.to_writer(&file).unwrap();
    }

    // File deserialization
    let file = File::open("serialized.txt").unwrap();
    let mut buf_reader = BufReader::new(file);

    loop {
        // Get BSON document size
        let mut size_buf = [0u8; 4];
        buf_reader.read_exact(&mut size_buf).unwrap();
        let doc_size = i32::from_le_bytes(size_buf) as usize;

        // Read in the rest of the document
        let mut doc_buf = vec![0u8; doc_size - 4];
        buf_reader.read_exact(&mut doc_buf).unwrap();

        // Concatenate the size and the body to form a proper BSON document
        let mut full_doc = size_buf.to_vec();
        full_doc.append(&mut doc_buf);

        // Deserialize
        let b: Move = bson::from_slice(&full_doc).unwrap();
        println!("(File) Deserialized Movement parameters: {:?}", b);

        if buf_reader.fill_buf().unwrap().is_empty() {
            break;
        }
    }

    // Vector serialization and deserialization
    for number in 0..5 {
        let direction: Direction = rand::random();
        let a = Move::new(number, direction);

        let ser_vec = bson::to_vec(&a).unwrap();

        let b: Move = bson::from_slice(&ser_vec).unwrap();
        println!("(Vec serialization) Movement parameters: {:?}", a);
        println!(
            "(Vec serialization) Deserialized Movement parameters: {:?}",
            b
        );
    }
}
