//! Game-agnostic rules for a monster-collecting RPG.
//!
//! Everything here is plain logic with no graphics or hardware access, so it runs on the GBA
//! and in ordinary `cargo test` on a desktop. Game content (species, moves, maps...) is supplied
//! as `'static` data through [`data::GameData`] and [`world::MapData`].

#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

pub mod battle;
pub mod data;
pub mod mon;
pub mod rng;
pub mod save;
pub mod storage;
pub mod text;
pub mod world;

#[cfg(test)]
mod test_data;
