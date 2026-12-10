//! Save data: a small versioned binary format, independent of how the game stores it.

use alloc::vec::Vec;

use crate::{
    data::{GameData, Status},
    mon::{MAX_MOVES, Mon, MoveSlot, NAME_LEN, Name, PARTY_SIZE},
    world::{Bag, Facing, Flags},
};

const MAGIC: &[u8; 4] = b"MRPG";
/// Version 2 added nicknames. Version 1 saves still load.
const VERSION: u8 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveData {
    pub map: u16,
    pub x: i32,
    pub y: i32,
    pub facing: Facing,
    pub party: Vec<Mon>,
    pub bag: Bag,
    pub flags: Flags,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadError {
    /// No save, or not one of ours.
    NotASave,
    /// Saved by a different version of the format.
    WrongVersion,
    /// Truncated or refers to content that no longer exists.
    Corrupt,
}

fn status_code(status: Option<Status>) -> u8 {
    match status {
        None => 0,
        Some(Status::Burn) => 1,
        Some(Status::Paralysis) => 2,
        Some(Status::Poison) => 3,
        Some(Status::Sleep) => 4,
    }
}

fn status_from(code: u8) -> Option<Option<Status>> {
    Some(match code {
        0 => None,
        1 => Some(Status::Burn),
        2 => Some(Status::Paralysis),
        3 => Some(Status::Poison),
        4 => Some(Status::Sleep),
        _ => return None,
    })
}

impl SaveData {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(256);
        out.extend_from_slice(MAGIC);
        out.push(VERSION);
        out.extend_from_slice(&self.map.to_le_bytes());
        out.extend_from_slice(&(self.x as i16).to_le_bytes());
        out.extend_from_slice(&(self.y as i16).to_le_bytes());
        out.push(self.facing as u8);
        out.push(self.party.len() as u8);
        for mon in &self.party {
            out.extend_from_slice(&mon.species.to_le_bytes());
            let name = mon.nickname.as_str().as_bytes();
            out.push(name.len() as u8);
            out.extend_from_slice(name);
            out.push(mon.level);
            out.extend_from_slice(&mon.exp.to_le_bytes());
            out.extend_from_slice(&mon.hp.to_le_bytes());
            out.push(status_code(mon.status));
            out.push(mon.sleep_turns);
            for slot in &mon.moves {
                match slot {
                    Some(m) => {
                        out.extend_from_slice(&m.id.to_le_bytes());
                        out.push(m.pp);
                    }
                    None => out.extend_from_slice(&[0xFF, 0xFF, 0]),
                }
            }
        }
        out.push(self.bag.0.len() as u8);
        for (item, count) in &self.bag.0 {
            out.push(*item);
            out.push(*count);
        }
        for word in self.flags.0 {
            out.extend_from_slice(&word.to_le_bytes());
        }
        let checksum = out
            .iter()
            .fold(0u16, |a, b| a.wrapping_mul(31).wrapping_add(*b as u16));
        out.extend_from_slice(&checksum.to_le_bytes());
        out
    }

    /// Reads a save, checking it against `data` so a save from older content fails cleanly.
    pub fn from_bytes(bytes: &[u8], data: &GameData) -> Result<Self, LoadError> {
        if bytes.len() < 5 || &bytes[..4] != MAGIC {
            return Err(LoadError::NotASave);
        }
        let version = bytes[4];
        if !(1..=VERSION).contains(&version) {
            return Err(LoadError::WrongVersion);
        }
        let mut r = Reader { bytes, pos: 5 };
        let map = r.u16()?;
        let x = r.i16()? as i32;
        let y = r.i16()? as i32;
        let facing = match r.u8()? {
            0 => Facing::Up,
            1 => Facing::Down,
            2 => Facing::Left,
            3 => Facing::Right,
            _ => return Err(LoadError::Corrupt),
        };
        let party_len = r.u8()? as usize;
        if party_len == 0 || party_len > PARTY_SIZE {
            return Err(LoadError::Corrupt);
        }
        let mut party = Vec::with_capacity(party_len);
        for _ in 0..party_len {
            let species = r.u16()?;
            if species as usize >= data.species.len() {
                return Err(LoadError::Corrupt);
            }
            let nickname = if version >= 2 {
                let len = r.u8()? as usize;
                if len > NAME_LEN {
                    return Err(LoadError::Corrupt);
                }
                let mut bytes = [0u8; NAME_LEN];
                for b in &mut bytes[..len] {
                    *b = r.u8()?;
                }
                let name = Name::new(core::str::from_utf8(&bytes[..len]).unwrap_or(""));
                if name.as_str().len() != len {
                    return Err(LoadError::Corrupt);
                }
                name
            } else {
                Name::EMPTY
            };
            let level = r.u8()?;
            let exp = r.u32()?;
            let hp = r.u16()?;
            let status = status_from(r.u8()?).ok_or(LoadError::Corrupt)?;
            let sleep_turns = r.u8()?;
            let mut moves = [None; MAX_MOVES];
            for slot in &mut moves {
                let id = r.u16()?;
                let pp = r.u8()?;
                if id != 0xFFFF {
                    if id as usize >= data.moves.len() {
                        return Err(LoadError::Corrupt);
                    }
                    *slot = Some(MoveSlot { id, pp });
                }
            }
            party.push(Mon {
                species,
                nickname,
                level,
                exp,
                hp,
                status,
                sleep_turns,
                moves,
            });
        }
        let bag_len = r.u8()? as usize;
        let mut bag = Bag::default();
        for _ in 0..bag_len {
            let item = r.u8()?;
            let count = r.u8()?;
            if item as usize >= data.items.len() {
                return Err(LoadError::Corrupt);
            }
            bag.add(item, count);
        }
        let mut flags = Flags::default();
        for word in &mut flags.0 {
            *word = r.u32()?;
        }
        let body_end = r.pos;
        let checksum = r.u16()?;
        let expected = bytes[..body_end]
            .iter()
            .fold(0u16, |a, b| a.wrapping_mul(31).wrapping_add(*b as u16));
        if checksum != expected {
            return Err(LoadError::Corrupt);
        }
        Ok(Self {
            map,
            x,
            y,
            facing,
            party,
            bag,
            flags,
        })
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], LoadError> {
        let slice = self
            .bytes
            .get(self.pos..self.pos + N)
            .ok_or(LoadError::Corrupt)?;
        self.pos += N;
        Ok(slice.try_into().expect("length checked"))
    }
    fn u8(&mut self) -> Result<u8, LoadError> {
        Ok(self.take::<1>()?[0])
    }
    fn u16(&mut self) -> Result<u16, LoadError> {
        Ok(u16::from_le_bytes(self.take()?))
    }
    fn i16(&mut self) -> Result<i16, LoadError> {
        Ok(i16::from_le_bytes(self.take()?))
    }
    fn u32(&mut self) -> Result<u32, LoadError> {
        Ok(u32::from_le_bytes(self.take()?))
    }
}
