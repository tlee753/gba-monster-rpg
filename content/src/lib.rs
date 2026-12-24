//! This game's content, generated from `data/*.json` by `build.rs`.
//!
//! Edit the JSON, not this crate's code: the build checks every reference (a misspelled move
//! name fails the build with a message saying where).

#![no_std]

use engine::{data::*, world::*};

/// Where a new game starts and what the player begins with.
#[derive(Debug)]
pub struct StartConfig {
    pub map: u16,
    pub x: i32,
    pub y: i32,
    pub facing: Facing,
    /// The monsters offered at the start of a new game; the player takes one.
    pub starters: &'static [SpeciesId],
    pub starter_level: u8,
    pub bag: &'static [(ItemId, u8)],
    /// Where the player wakes up after losing every battle-ready monster.
    pub heal_map: u16,
    pub heal_x: i32,
    pub heal_y: i32,
}

/// A place on the region map, in tiles. Towns can be flown to once visited.
#[derive(Debug)]
pub struct RegionPin {
    pub map: u16,
    pub x: u8,
    pub y: u8,
    pub town: bool,
}

include!(concat!(env!("OUT_DIR"), "/content.rs"));
