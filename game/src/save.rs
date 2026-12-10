//! Battery-backed save (SRAM) holding the engine's `SaveData` bytes.

use alloc::vec::Vec;

use agb::save::{SaveManager, SaveSlotManager};
use content::GAME;
use engine::save::SaveData;

/// Change this when you start your own game so old saves from the template are ignored.
const MAGIC: [u8; 32] = *b"gba-monster-rpg template save v1";

pub struct Saves(Option<SaveSlotManager>);

impl Saves {
    pub fn new(save: &mut SaveManager) -> Self {
        Self(save.init_sram(1, MAGIC).ok())
    }

    pub fn load(&mut self) -> Option<SaveData> {
        // Stored as a serde byte sequence; a newtype around it (as older builds used) has the
        // same encoding, so their saves still load.
        let bytes: Vec<u8> = self.0.as_mut()?.read(0).ok()?;
        SaveData::from_bytes(&bytes, &GAME).ok()
    }

    pub fn write(&mut self, state: &SaveData) -> bool {
        match self.0.as_mut() {
            Some(m) => m.write(0, &state.to_bytes(), &()).is_ok(),
            None => false,
        }
    }
}
