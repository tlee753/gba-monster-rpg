//! Monster storage: the boxes on the PC, for monsters beyond the party of six.

use alloc::vec::Vec;

use crate::mon::Mon;

/// How many boxes there are, and how many monsters each holds.
pub const BOX_COUNT: usize = 8;
pub const BOX_SIZE: usize = 30;

/// The PC's boxes. Each box is a list with no gaps: taking a monster out closes the gap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Storage {
    pub boxes: Vec<Vec<Mon>>,
}

impl Default for Storage {
    fn default() -> Self {
        Self {
            boxes: (0..BOX_COUNT).map(|_| Vec::new()).collect(),
        }
    }
}

impl Storage {
    /// Puts `mon` in box `preferred`, or the next box after it with room (wrapping around).
    /// Returns the box it went into, or gives the monster back if every box is full.
    pub fn deposit(&mut self, preferred: usize, mon: Mon) -> Result<usize, Mon> {
        let n = self.boxes.len();
        match (0..n)
            .map(|k| (preferred + k) % n)
            .find(|&b| self.boxes[b].len() < BOX_SIZE)
        {
            Some(b) => {
                self.boxes[b].push(mon);
                Ok(b)
            }
            None => Err(mon),
        }
    }

    /// Takes monster `index` out of box `b`.
    pub fn take(&mut self, b: usize, index: usize) -> Mon {
        self.boxes[b].remove(index)
    }

    /// Moves monster `index` of box `from` to the end of box `to`; false (and nothing moves)
    /// if `to` is full.
    pub fn move_to(&mut self, from: usize, index: usize, to: usize) -> bool {
        if from == to {
            return true;
        }
        if self.boxes[to].len() >= BOX_SIZE {
            return false;
        }
        let mon = self.boxes[from].remove(index);
        self.boxes[to].push(mon);
        true
    }

    pub fn len(&self) -> usize {
        self.boxes.iter().map(Vec::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_data::{DATA, EMBERPUP};

    fn mon() -> Mon {
        Mon::new(&DATA, EMBERPUP, 5)
    }

    #[test]
    fn deposit_fills_the_preferred_box_then_moves_on() {
        let mut s = Storage::default();
        for _ in 0..BOX_SIZE {
            assert_eq!(s.deposit(2, mon()), Ok(2));
        }
        assert_eq!(s.deposit(2, mon()), Ok(3));
        // Wraps round from the last box.
        assert_eq!(s.deposit(BOX_COUNT - 1, mon()), Ok(BOX_COUNT - 1));
        assert_eq!(s.len(), BOX_SIZE + 2);
    }

    #[test]
    fn deposit_fails_when_every_box_is_full() {
        let mut s = Storage::default();
        for b in &mut s.boxes {
            b.resize(BOX_SIZE, mon());
        }
        assert!(s.deposit(0, mon()).is_err());
    }

    #[test]
    fn move_to_a_full_box_does_nothing() {
        let mut s = Storage::default();
        s.boxes[1].resize(BOX_SIZE, mon());
        s.deposit(0, mon()).unwrap();
        assert!(!s.move_to(0, 0, 1));
        assert_eq!(s.boxes[0].len(), 1);
        assert!(s.move_to(0, 0, 2));
        assert_eq!((s.boxes[0].len(), s.boxes[2].len()), (0, 1));
    }
}
