//! The cartridge: its ROM, any RAM on its board, and which board it is.
//!
//! **A cartridge does not say which board it has.** Our own table, by the SHA-1 of its data, says
//! so for the cartridges whose board is known ([`BOARDS`]). It is made from what games do in our lab
//! (a game that writes to its slot and reads it back has RAM there), and from the documents below,
//! and never from another emulator's lists. Any other cartridge is ROM only.
//!
//! The memory map is "mostly defined by the cartridge": the console gives it all of $0000 to $BFFF,
//! and a cartridge can turn the console's own RAM off and take $C000 to $FFFF too (pin B03)
//! (Charles MacDonald, "Sega SC-3000H hardware notes", 2004, section 3).

use std::fmt;

/// The boards there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Board {
    /// ROM only, from $0000. A smaller ROM is seen again above itself: MacDonald (section 3)
    /// found Safari Hunting's 16 KB at $0000 and again at $4000. That every smaller ROM does so is
    /// a guess from that one board.
    Rom,
    /// ROM, and RAM on the board from $8000 to $BFFF, seen again every `size` bytes. MacDonald
    /// (section 3) describes such a socket for 2 KB on Safari Hunting's board, and 16 KB on BASIC
    /// Level III A's.
    RamAt8000 {
        /// Bytes of RAM.
        size: usize,
    },
    /// ROM, RAM on the board from $8000 to $FFFF, and the console's own RAM off: BASIC Level III
    /// with all four of its RAM chips (MacDonald, section 3).
    Basic,
    /// Taiwanese Type A board: 8 KB RAM mapped at $2000 to $3FFF alongside ROM (SMS Power!,
    /// "SG-1000 Mappers").
    TaiwaneseRamA,
    /// Taiwanese Type B board: 8 KB RAM mapped at $C000 to $FFFF (mirrored every 8 KB), turning
    /// the console's own 1 KB RAM off (SMS Power!, "SG-1000 Mappers").
    TaiwaneseRamB,
}

/// What the table says of each board that is known, by the SHA-1 of the cartridge's data in lower
/// case. Made from what games do in our lab (`docs/status.md` says how), one entry for each.
pub const BOARDS: &[(&str, Board)] = &[
    // The Castle (Japan): it writes over 70,000 times to $8000-$9FFF in its first 300 frames, and
    // does not start without RAM there (sgemu-dev, `unanswered_writes`). 8 KB, from that window.
    ("2681786bffccf58b59410c331865d30a4d027087", Board::RamAt8000 { size: 0x2000 }),
    // The SC-3000's programs, each run on the SC-3000 with `sgemu-dev --sc3000`, first as ROM only
    // and then on the boards that `--board` gives, with keys typed (`--type`).
    //
    // BASIC Level III (Europe, Australia, New Zealand), "Export Version With Diereses": as ROM only
    // a black screen, and 1,002 writes to $8000-$9FFF in 600 frames. With 16 KB it says "12284
    // Bytes free", and takes, lists and runs a program typed in. 16 KB is what MacDonald found on
    // his PAL BASIC Level III A (section 3).
    ("a43aef367857a681decea52377c2e7a992c2ac68", Board::RamAt8000 { size: 0x4000 }),
    // BASIC Level III (Japan): the same as the one above, with the same 12284 bytes. Its board is
    // not in what we read; 16 KB as on MacDonald's (guess). On 32 KB (`Board::Basic`) it says
    // "26620 Bytes free".
    ("b1a8585a9afff962e8fd0e79b3305199da4e4562", Board::RamAt8000 { size: 0x4000 }),
    // BASIC Level II (Japan): as ROM only "515 Bytes free", after one write to $8000-$9FFF. With
    // 2 KB there "2043 Bytes free", and the same with 4, 8, 16 and 32 KB: it uses 2 KB. With 1 KB a
    // black screen. 2 KB, all that it uses (guess for the board).
    ("1fa9f4ec347681d7909415b6d06179e44b0fcd5e", Board::RamAt8000 { size: 0x800 }),
    // Electronic Salesman (Japan) (Proto): as ROM only a black screen, and 421,542 writes to
    // $8000-$9FFF in 600 frames. With 8 KB its title; with 1, 2 or 4 KB other pictures. 8 KB, the
    // window that it writes to. It stays on its title whatever is pressed, on 8, 16 or 32 KB.
    ("edb9c6eb389df4165e81658a21c0a8b18a0457d4", Board::RamAt8000 { size: 0x2000 }),
    // Home BASIC (Japan): as ROM only a black screen, and 8,892 writes to $8000-$9FFF and 8,192
    // (each byte once) to $A000-$BFFF in 600 frames. With 16 KB its menu, whose BASIC says "11506
    // Bytes free"; with 8 KB a black screen. 16 KB, the window that it writes to. Whether its
    // board has more with the console's RAM off is not seen (guess: no); on 32 KB
    // (`Board::Basic`) it says "25842 Bytes free".
    ("f1e1e7e9687cf4f9f498779a44134c2d70bb8d4b", Board::RamAt8000 { size: 0x4000 }),
    // Music Editor (Europe, Australia, New Zealand) and (Japan): as ROM only a black screen, and
    // about 2.5 and 2.7 million writes to $8000-$9FFF in 600 frames. With 1 KB or more, its title
    // and its menu. 8 KB, the window that it writes to (guess: how much it uses for music is not
    // seen).
    ("61f40e4b7576d4d55322f3d6eef2038aa784336e", Board::RamAt8000 { size: 0x2000 }),
    ("a2137e818242e8b361d5d5677797034c55fb1a2d", Board::RamAt8000 { size: 0x2000 }),
];

/// Why a file cannot be a cartridge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// It is empty.
    Empty,
    /// It is bigger than the 48 KB that the slot shows without a board with banks.
    TooBig(usize),
    /// A board with RAM was asked for with none: `RamAt8000 { size: 0 }`, or more than the 16 KB
    /// from $8000 to $BFFF.
    RamSize(usize),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "the file is empty"),
            Self::TooBig(size) => {
                write!(f, "{size} bytes is more than this console's cartridges have")
            }
            Self::RamSize(size) => write!(f, "a board cannot have {size} bytes of RAM at $8000"),
        }
    }
}

impl std::error::Error for Error {}

/// A cartridge in the slot.
#[derive(Clone, Debug)]
pub struct Cartridge {
    rom: Vec<u8>,
    /// The ROM's size rounded up to a power of two, less one: where it repeats.
    mask: usize,
    board: Board,
    /// The board's RAM, if it has any.
    pub(crate) ram: Vec<u8>,
    sha1: String,
    /// Writes to the slot that nothing on the board took, for each 8 KB of $0000 to $BFFF: how the
    /// lab finds a board with RAM that the table does not have yet. It is not state.
    unanswered: [u32; 6],
}

/// The most that the slot shows: $0000 to $BFFF.
const SLOT: usize = 0xC000;

impl Cartridge {
    /// A cartridge from a file of its ROM.
    ///
    /// # Errors
    /// The file is empty or too big.
    pub fn load(file: &[u8]) -> Result<Self, Error> {
        let sha1 = sha1_smol::Sha1::from(file).digest().to_string();
        let board =
            BOARDS.iter().find(|(sum, _)| *sum == sha1).map_or(Board::Rom, |&(_, board)| board);
        Self::load_as(file, board)
    }

    /// A cartridge from a file of its ROM, on the board given and not the table's: for the lab and
    /// developers, to find which board a game needs (`sgemu-dev --board`).
    ///
    /// # Errors
    /// The file is empty or too big for the board.
    pub fn load_as(file: &[u8], board: Board) -> Result<Self, Error> {
        if file.is_empty() {
            return Err(Error::Empty);
        }
        if let Board::RamAt8000 { size } = board
            && !(1..=0x4000).contains(&size)
        {
            return Err(Error::RamSize(size));
        }
        let sha1 = sha1_smol::Sha1::from(file).digest().to_string();
        let fits = match board {
            Board::Rom | Board::TaiwaneseRamA | Board::TaiwaneseRamB => SLOT,
            Board::RamAt8000 { .. } | Board::Basic => 0x8000,
        };
        if file.len() > fits {
            return Err(Error::TooBig(file.len()));
        }
        let ram = match board {
            Board::Rom => Vec::new(),
            Board::RamAt8000 { size } => vec![0; size],
            Board::Basic => vec![0; 0x8000],
            Board::TaiwaneseRamA | Board::TaiwaneseRamB => vec![0; 0x2000],
        };
        let mask = file.len().next_power_of_two() - 1;
        Ok(Self { rom: file.to_vec(), mask, board, ram, sha1, unanswered: [0; 6] })
    }

    /// Which board it is.
    #[must_use]
    pub fn board(&self) -> Board {
        self.board
    }

    /// The SHA-1 of its data in lower case: what names it in results.
    #[must_use]
    pub fn sha1(&self) -> &str {
        &self.sha1
    }

    /// Whether the console's own RAM is on.
    #[must_use]
    pub fn console_ram(&self) -> bool {
        !matches!(self.board, Board::Basic | Board::TaiwaneseRamB)
    }

    /// A read in its part of memory, or `None` where nothing on the board answers.
    #[must_use]
    pub fn read(&self, address: u16) -> Option<u8> {
        let at = usize::from(address);
        match self.board {
            Board::RamAt8000 { size } if (0x8000..SLOT).contains(&at) => Some(self.ram[at % size]),
            Board::Basic if at >= 0x8000 => Some(self.ram[at - 0x8000]),
            Board::TaiwaneseRamA if (0x2000..0x4000).contains(&at) => Some(self.ram[at - 0x2000]),
            Board::TaiwaneseRamB if at >= 0xC000 => Some(self.ram[(at - 0xC000) & 0x1FFF]),
            _ if at < SLOT => self.rom.get(at & self.mask).copied(),
            _ => None,
        }
    }

    /// A write in its part of memory. ROM takes none.
    pub fn write(&mut self, address: u16, value: u8) {
        let at = usize::from(address);
        match self.board {
            Board::RamAt8000 { size } if (0x8000..SLOT).contains(&at) => {
                self.ram[at % size] = value
            }
            Board::Basic if at >= 0x8000 => self.ram[at - 0x8000] = value,
            Board::TaiwaneseRamA if (0x2000..0x4000).contains(&at) => {
                self.ram[at - 0x2000] = value;
            }
            Board::TaiwaneseRamB if at >= 0xC000 => {
                self.ram[(at - 0xC000) & 0x1FFF] = value;
            }
            _ if at < SLOT => {
                self.unanswered[at >> 13] = self.unanswered[at >> 13].saturating_add(1);
            }
            _ => {}
        }
    }

    /// How many writes to each 8 KB of the slot nothing on the board took, since it was loaded. A
    /// game that writes to its slot again and again has RAM there.
    #[must_use]
    pub fn unanswered_writes(&self) -> [u32; 6] {
        self.unanswered
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_rom_is_seen_again_above_itself() {
        let rom: Vec<u8> = (0..0x4000).map(|at| (at >> 8) as u8).collect();
        let cartridge = Cartridge::load(&rom).unwrap();
        assert_eq!(cartridge.read(0x4123), Some(0x01));
        assert_eq!(cartridge.read(0x8000), Some(0x00));
        assert_eq!(cartridge.read(0xC000), None);
    }

    #[test]
    fn a_board_with_no_ram_or_too_much_is_refused() {
        for size in [0, 0x4001] {
            let board = Board::RamAt8000 { size };
            assert_eq!(Cartridge::load_as(&[0; 0x2000], board).unwrap_err(), Error::RamSize(size));
        }
    }

    #[test]
    fn a_rom_takes_no_writes() {
        let mut cartridge = Cartridge::load(&[0xAA; 0x2000]).unwrap();
        cartridge.write(0x0000, 0x55);
        assert_eq!(cartridge.read(0x0000), Some(0xAA));
    }

    #[test]
    fn a_file_bigger_than_the_slot_is_refused() {
        assert_eq!(Cartridge::load(&[0; 0xC001]).unwrap_err(), Error::TooBig(0xC001));
        assert_eq!(Cartridge::load(&[]).unwrap_err(), Error::Empty);
    }

    #[test]
    fn its_name_is_the_sha1_of_its_data() {
        let cartridge = Cartridge::load(b"abc").unwrap();
        assert_eq!(cartridge.sha1(), "a9993e364706816aba3e25717850c26c9cd0d89d");
    }
}
