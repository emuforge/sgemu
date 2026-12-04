//! The SC-3000's keyboard: 62 keys and the two joysticks in a matrix of 8 rows and 12 columns, and
//! the RESET key on `/NMI`.
//!
//! Everything here is from Charles MacDonald, "Sega SC-3000H hardware notes" (2004), section 5,
//! unless a comment says otherwise. The PPI's port C picks a row through a 74LS145, and the row's
//! 12 columns are read as port A bits 0 to 7 and port B bits 0 to 3 ([`crate::ppi`]). Rows 0 to 6
//! are the keys, and row 7 the joysticks, with the same bits as the SG-1000's pads
//! ([`crate::input`]).
//!
//! **Pressed keys read 0.** MacDonald's text says both that the columns are "active low inputs"
//! with pull-ups, and, above his table, that a pressed key "returns one". We follow the first:
//! the same section says that an unused place "always returns 1", the joysticks of row 7 read 0
//! while pressed as SMS Power!'s "Joypad" page says of the same pads, and SC-3000 BASIC reads no
//! key as held at power on only this way (what games do: `docs/hw/keyboard.md`).
//!
//! **Ghosting.** There are no diodes in what MacDonald describes, so a held key joins its row to
//! its column. A column reads 0 when a path of held keys joins it to the chosen row. MacDonald
//! gives two rules, each one step of such a path, and says that the joysticks follow them too;
//! that longer paths do the same is a guess from the circuit.

/// Where a key is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// In the matrix: its row (0 to 6) and column (0 to 11: port A bits 0 to 7, then port B bits
    /// 0 to 3).
    Matrix {
        /// The row, which port C chooses.
        row: u8,
        /// The column, which is read.
        column: u8,
    },
    /// The RESET key, which is on the Z80's `/NMI` and not in the matrix.
    Reset,
}

/// A key of the SC-3000.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key {
    /// Its name, as on the key: the letter or sign, or the word.
    pub name: &'static str,
    /// Where it is.
    pub place: Place,
}

const fn key(name: &'static str, row: u8, column: u8) -> Key {
    Key { name, place: Place::Matrix { row, column } }
}

/// The SC-3000's keys, in the order of the bits that [`crate::Console::set_keys`] takes. ENG
/// DIER'S switches between the English and the Japanese letters, PI is the π key, and the four
/// arrows are the cursor keys.
pub const KEYS: [Key; 63] = [
    // Column 0 to 3 of every row, from row 0.
    key("1", 0, 0),
    key("Q", 0, 1),
    key("A", 0, 2),
    key("Z", 0, 3),
    key("2", 1, 0),
    key("W", 1, 1),
    key("S", 1, 2),
    key("X", 1, 3),
    key("3", 2, 0),
    key("E", 2, 1),
    key("D", 2, 2),
    key("C", 2, 3),
    key("4", 3, 0),
    key("R", 3, 1),
    key("F", 3, 2),
    key("V", 3, 3),
    key("5", 4, 0),
    key("T", 4, 1),
    key("G", 4, 2),
    key("B", 4, 3),
    key("6", 5, 0),
    key("Y", 5, 1),
    key("H", 5, 2),
    key("N", 5, 3),
    key("7", 6, 0),
    key("U", 6, 1),
    key("J", 6, 2),
    key("M", 6, 3),
    // Column 4 to 11.
    key("ENG DIER'S", 0, 4),
    key(",", 0, 5),
    key("K", 0, 6),
    key("I", 0, 7),
    key("8", 0, 8),
    key("SPACE", 1, 4),
    key(".", 1, 5),
    key("L", 1, 6),
    key("O", 1, 7),
    key("9", 1, 8),
    key("HOME CLR", 2, 4),
    key("/", 2, 5),
    key(";", 2, 6),
    key("P", 2, 7),
    key("0", 2, 8),
    key("INS DEL", 3, 4),
    key("PI", 3, 5),
    key(":", 3, 6),
    key("@", 3, 7),
    key("-", 3, 8),
    key("DOWN", 4, 5),
    key("]", 4, 6),
    key("[", 4, 7),
    key("^", 4, 8),
    key("LEFT", 5, 5),
    key("CR", 5, 6),
    key("YEN", 5, 8),
    key("FUNC", 5, 11),
    key("RIGHT", 6, 5),
    key("UP", 6, 6),
    key("BREAK", 6, 8),
    key("GRAPH", 6, 9),
    key("CTRL", 6, 10),
    key("SHIFT", 6, 11),
    Key { name: "RESET", place: Place::Reset },
];

/// The bit of the RESET key, the last of [`KEYS`].
pub const RESET: u64 = 1 << 62;

/// The bit of [`KEYS`] that has this name, for tests and tools.
#[must_use]
pub fn bit(name: &str) -> Option<u64> {
    KEYS.iter().position(|key| key.name == name).map(|at| 1 << at)
}

/// The keys of rows 0 to 6 and the joysticks of row 7, as they are held now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Matrix {
    /// For each row, its columns that a held key joins it to.
    rows: [u16; 8],
}

impl Matrix {
    /// What is held now: the keys, a bit for each of [`KEYS`], and the two pads as in
    /// [`crate::input::button`] (pause is not in the matrix). Whether RESET is held is
    /// [`Matrix::reset`].
    #[must_use]
    pub fn new(keys: u64, pads: [u16; 2]) -> Self {
        let mut rows = [0; 8];
        for (at, key) in KEYS.iter().enumerate() {
            if let Place::Matrix { row, column } = key.place
                && keys >> at & 1 != 0
            {
                rows[usize::from(row)] |= 1 << column;
            }
        }
        // Row 7: port A bits 0 to 7 and port B bits 0 to 3 are 1U, 1D, 1L, 1R, 1TL, 1TR, 2U, 2D,
        // 2L, 2R, 2TL and 2TR (section 5), the six buttons of each pad in `button`'s order.
        let [one, two] = pads.map(|held| held & 0x3F);
        rows[7] = one | two << 6;
        Self { rows }
    }

    /// The columns that read 0 when `row` is chosen: those that a path of held keys joins to it.
    #[must_use]
    pub fn columns(&self, row: usize) -> u16 {
        let mut rows = 1u8 << row;
        let mut columns = 0;
        loop {
            let reached =
                (0..8).filter(|&r| rows >> r & 1 != 0).fold(columns, |all, r| all | self.rows[r]);
            let joined =
                (0..8).filter(|&r| self.rows[r] & reached != 0).fold(rows, |all, r| all | 1 << r);
            if (reached, joined) == (columns, rows) {
                return columns;
            }
            (columns, rows) = (reached, joined);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::button;

    fn held(names: &[&str]) -> u64 {
        names.iter().map(|name| bit(name).unwrap_or_else(|| panic!("no key {name}"))).sum()
    }

    #[test]
    fn every_key_has_a_place_of_its_own() {
        let mut seen = std::collections::HashSet::new();
        for key in KEYS {
            assert!(seen.insert(key.place), "{}", key.name);
            if let Place::Matrix { row, column } = key.place {
                assert!(row < 7 && column < 12, "{}", key.name);
            }
        }
    }

    #[test]
    fn a_key_reads_on_its_own_row_and_column_only() {
        let matrix = Matrix::new(held(&["K"]), [0; 2]);
        assert_eq!(matrix.columns(0), 1 << 6);
        for row in 1..8 {
            assert_eq!(matrix.columns(row), 0, "row {row}");
        }
        let matrix = Matrix::new(held(&["SHIFT", "YEN"]), [0; 2]);
        assert_eq!((matrix.columns(5), matrix.columns(6)), (1 << 8, 1 << 11));
    }

    #[test]
    fn the_joysticks_are_row_7() {
        let matrix = Matrix::new(0, [button::UP | button::TWO, button::LEFT | button::ONE]);
        assert_eq!(matrix.columns(7), 1 << 0 | 1 << 5 | 1 << 8 | 1 << 10);
        assert_eq!(matrix.columns(0), 0);
        let pause = Matrix::new(0, [button::PAUSE; 2]);
        assert_eq!(pause.columns(7), 0, "pause is not in the matrix");
    }

    // MacDonald's first example: with 1, Q, A and Z held, 2 makes W, S and X read as held.
    #[test]
    fn keys_held_on_one_row_ghost_on_another_row_that_shares_a_column() {
        let matrix = Matrix::new(held(&["1", "Q", "A", "Z", "2"]), [0; 2]);
        assert_eq!(matrix.columns(1), 0b1111);
        let without = Matrix::new(held(&["1", "Q", "A", "Z"]), [0; 2]);
        assert_eq!(without.columns(1), 0);
    }

    // MacDonald's second example: with 1, 2, 3 and 4 held, Q makes W, E and R read as held.
    #[test]
    fn keys_held_in_one_column_ghost_in_another_column_that_shares_a_row() {
        let matrix = Matrix::new(held(&["1", "2", "3", "4", "Q"]), [0; 2]);
        for row in 0..4 {
            assert_eq!(matrix.columns(row), 0b11, "row {row}");
        }
        assert_eq!(matrix.columns(4), 0);
    }

    #[test]
    fn a_longer_path_of_held_keys_ghosts_too() {
        // Q joins row 0 to column 1, W column 1 to row 1, S row 1 to column 2, D column 2 to
        // row 2, and C row 2 to column 3: through two other rows (a guess, as above).
        let matrix = Matrix::new(held(&["Q", "W", "S", "D", "C"]), [0; 2]);
        assert_eq!(matrix.columns(0), 0b1110);
        // SHIFT and FUNC share column 11, so YEN, on FUNC's row, is seen on SHIFT's.
        let matrix = Matrix::new(held(&["SHIFT", "FUNC", "YEN"]), [0; 2]);
        assert_eq!(matrix.columns(6), 1 << 8 | 1 << 11);
    }

    #[test]
    fn the_joysticks_ghost_with_the_keys() {
        // Pad 1's up (row 7, column 0) and 1 (row 0, column 0) join row 0 to row 7, so Q (row 0,
        // column 1) reads as pad 1's down.
        let matrix = Matrix::new(held(&["1", "Q"]), [button::UP, 0]);
        assert_eq!(matrix.columns(7), 0b11);
    }

    #[test]
    fn reset_is_not_in_the_matrix() {
        let matrix = Matrix::new(held(&["RESET"]), [0; 2]);
        assert!((0..8).all(|row| matrix.columns(row) == 0));
    }
}
