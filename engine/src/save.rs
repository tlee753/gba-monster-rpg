//! Save data: a small versioned binary format, independent of how the game stores it.

use alloc::vec::Vec;

use crate::{
    data::{GameData, Status},
    mon::{MAX_MOVES, Mon, MoveSlot, NAME_LEN, Name, PARTY_SIZE},
    storage::{BOX_COUNT, BOX_SIZE, Storage},
    world::{Bag, Facing, Flags, MapSet, SpeciesSet},
};

const MAGIC: &[u8; 4] = b"MRPG";
/// Version 2 added nicknames, version 3 the player record, version 4 the storage boxes and
/// version 5 the maps visited. Version 6 renumbered the species (each evolution now follows
/// the species it evolves from) and reshaped the routes, so older saves no longer load and
/// the game starts anew. Version 7 has room for 256 maps visited (version 6 had 64); a
/// version 6 save still loads, but the maps were redrawn, so its position is [`UNPLACED`].
/// Version 8 changes nothing in the format, but the maps were redrawn again (round 9's
/// sci-fi towns), so a version 7 save loads [`UNPLACED`] too.
const VERSION: u8 = 8;

/// `SaveData::x` and `y` of a save from before the maps were redrawn: the game puts the
/// player at the map's respawn spot instead.
pub const UNPLACED: i32 = -1;

/// The player's own details, for the player card and the dex.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Player {
    /// Empty until the player is named.
    pub name: Name,
    pub money: u32,
    /// One bit per badge.
    pub badges: u8,
    pub seen: SpeciesSet,
    pub caught: SpeciesSet,
    /// Maps the player has been to (towns among them can be flown to from the region map).
    pub visited: MapSet,
}

impl Player {
    /// A player who has seen and caught just the species in `party` (for a new game, and for
    /// saves from before the dex existed).
    pub fn from_party(party: &[Mon]) -> Self {
        let mut p = Self::default();
        for m in party {
            p.seen.insert(m.species);
            p.caught.insert(m.species);
        }
        p
    }

    pub fn badge_count(&self) -> u32 {
        self.badges.count_ones()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveData {
    pub map: u16,
    pub x: i32,
    pub y: i32,
    pub facing: Facing,
    pub party: Vec<Mon>,
    pub bag: Bag,
    pub flags: Flags,
    pub player: Player,
    pub storage: Storage,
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
            write_mon(&mut out, mon);
        }
        out.push(self.bag.0.len() as u8);
        for (item, count) in &self.bag.0 {
            out.push(*item);
            out.push(*count);
        }
        for word in self.flags.0 {
            out.extend_from_slice(&word.to_le_bytes());
        }
        let p = &self.player;
        write_name(&mut out, p.name);
        out.extend_from_slice(&p.money.to_le_bytes());
        out.push(p.badges);
        for word in p.seen.0.iter().chain(&p.caught.0).chain(&p.visited.0) {
            out.extend_from_slice(&word.to_le_bytes());
        }
        out.push(self.storage.boxes.len() as u8);
        for b in &self.storage.boxes {
            out.push(b.len() as u8);
            for mon in b {
                write_mon(&mut out, mon);
            }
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
        if !(6..=VERSION).contains(&version) {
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
            party.push(r.mon(data)?);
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
        let mut player = Player {
            name: r.name()?,
            money: r.u32()?,
            badges: r.u8()?,
            ..Player::default()
        };
        // Version 6 kept 64 maps visited.
        let visited_words = if version == 6 {
            2
        } else {
            player.visited.0.len()
        };
        for word in player
            .seen
            .0
            .iter_mut()
            .chain(&mut player.caught.0)
            .chain(player.visited.0.iter_mut().take(visited_words))
        {
            *word = r.u32()?;
        }
        let mut storage = Storage::default();
        let boxes = r.u8()? as usize;
        if boxes != BOX_COUNT {
            return Err(LoadError::Corrupt);
        }
        for b in &mut storage.boxes {
            let len = r.u8()? as usize;
            if len > BOX_SIZE {
                return Err(LoadError::Corrupt);
            }
            for _ in 0..len {
                b.push(r.mon(data)?);
            }
        }
        let body_end = r.pos;
        let checksum = r.u16()?;
        let expected = bytes[..body_end]
            .iter()
            .fold(0u16, |a, b| a.wrapping_mul(31).wrapping_add(*b as u16));
        if checksum != expected {
            return Err(LoadError::Corrupt);
        }
        let (x, y) = if version < VERSION {
            (UNPLACED, UNPLACED)
        } else {
            (x, y)
        };
        Ok(Self {
            map,
            x,
            y,
            facing,
            party,
            bag,
            flags,
            player,
            storage,
        })
    }
}

fn write_mon(out: &mut Vec<u8>, mon: &Mon) {
    out.extend_from_slice(&mon.species.to_le_bytes());
    write_name(out, mon.nickname);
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

fn write_name(out: &mut Vec<u8>, name: Name) {
    let bytes = name.as_str().as_bytes();
    out.push(bytes.len() as u8);
    out.extend_from_slice(bytes);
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
    /// One monster, as [`write_mon`] wrote it.
    fn mon(&mut self, data: &GameData) -> Result<Mon, LoadError> {
        let species = self.u16()?;
        if species as usize >= data.species.len() {
            return Err(LoadError::Corrupt);
        }
        let nickname = self.name()?;
        let level = self.u8()?;
        let exp = self.u32()?;
        let hp = self.u16()?;
        let status = status_from(self.u8()?).ok_or(LoadError::Corrupt)?;
        let sleep_turns = self.u8()?;
        let mut moves = [None; MAX_MOVES];
        for slot in &mut moves {
            let id = self.u16()?;
            let pp = self.u8()?;
            if id != 0xFFFF {
                if id as usize >= data.moves.len() {
                    return Err(LoadError::Corrupt);
                }
                *slot = Some(MoveSlot { id, pp });
            }
        }
        Ok(Mon {
            species,
            nickname,
            level,
            exp,
            hp,
            status,
            sleep_turns,
            moves,
        })
    }

    /// A length byte, then that many bytes of name.
    fn name(&mut self) -> Result<Name, LoadError> {
        let len = self.u8()? as usize;
        if len > NAME_LEN {
            return Err(LoadError::Corrupt);
        }
        let mut bytes = [0u8; NAME_LEN];
        for b in &mut bytes[..len] {
            *b = self.u8()?;
        }
        let name = Name::new(core::str::from_utf8(&bytes[..len]).unwrap_or(""));
        if name.as_str().len() != len {
            return Err(LoadError::Corrupt);
        }
        Ok(name)
    }
}
