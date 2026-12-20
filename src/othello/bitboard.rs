use crate::othello::{Position, constants::POSITIONS};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Represents a 8x8 board as a `u64`.
///
/// There are no restrictions placed on the bits represented, unlike the
/// similar [`Position`] where only a single bit may be set.
///
/// [`Position`]: crate::othello::Position
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bitboard(pub(crate) u64);

impl Bitboard {
    /// A bitboard with all 64 bits set to 1.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::Bitboard;
    ///
    /// assert_eq!(Bitboard::FILLED.count_set(), 64);
    /// assert_eq!(Bitboard::FILLED.raw(), u64::MAX);
    /// ```
    pub const FILLED: Self = Bitboard(u64::MAX);

    /// A bitboard with all 64 bits set to 0.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::Bitboard;
    ///
    /// assert_eq!(Bitboard::EMPTY.count_set(), 0);
    /// assert!(Bitboard::EMPTY.is_empty());
    /// ```
    pub const EMPTY: Self = Bitboard(0);

    /// Retrieves the underlying u64.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::Bitboard;
    ///
    /// assert_eq!(Bitboard::EMPTY.raw(), 0);
    /// ```
    #[must_use]
    #[inline]
    pub const fn raw(self) -> u64 {
        self.0
    }

    /// Returns true if and only if no bits are set.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::Bitboard;
    ///
    /// assert!(Bitboard::EMPTY.is_empty());
    /// ```
    #[must_use]
    #[inline]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Counts the number of set bits.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::Bitboard;
    ///
    /// assert_eq!(Bitboard::FILLED.count_set(), 64);
    /// ```
    #[must_use]
    #[inline]
    #[expect(clippy::cast_possible_truncation)]
    pub const fn count_set(self) -> u8 {
        self.0.count_ones() as u8
    }

    /// Counts the number of bits that are set to zero.
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::Bitboard;
    ///
    /// assert_eq!(Bitboard::FILLED.count_empty(), 0);
    /// ```
    #[must_use]
    #[inline]
    #[expect(clippy::cast_possible_truncation)]
    pub const fn count_empty(self) -> u8 {
        self.0.count_zeros() as u8
    }

    /// Extracts each bit as its own bitboard.
    ///
    /// Bits are yielded from least significant bit to most significant bit
    /// (`h8` to `a1`).
    ///
    /// For example, given the following (tiny) bitboard:
    /// ```text
    /// 111
    /// 000
    /// 111
    /// ```
    ///
    /// The iterator will break up that bitboard and yield the following
    /// bitboards:
    /// ```text
    /// 000    000    000    000    000    000    001    010    100
    /// 000 => 000 => 000 => 000 => 000 => 000 => 000 => 000 => 000
    /// 001    010    100    000    000    000    000    000    000
    /// ```
    /// The iterator always returns 64 bitboards.
    ///
    /// To iterate over only the set bits, use [`hot_bits`] instead.
    ///
    /// [`hot_bits`]: crate::othello::Bitboard::hot_bits
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::Bitboard;
    ///
    /// assert_eq!(Bitboard::FILLED.bits().len(), 64);
    ///  ```
    #[inline]
    pub fn bits(self) -> impl ExactSizeIterator<Item = Bitboard> {
        POSITIONS.iter().rev().map(move |m| self & *m)
    }

    /// Extracts each bit set to one as its own bitboard.
    ///
    /// Set bits are yielded from least significant bit to most significant bit
    /// (`h8` to `a1`).
    ///
    /// For example, given the following (tiny) bitboard:
    /// ```text
    /// 100
    /// 000
    /// 001
    /// ```
    ///
    /// The iterator breaks up that bitboard and yields the following
    /// bitboards:
    /// ```text
    /// 000    100
    /// 000 => 000
    /// 001    000
    /// ```
    ///
    /// To iterate over all 64 squares, including unset bits, use [`bits`]
    /// instead.
    ///
    /// [`bits`]: crate::othello::Bitboard::bits
    ///
    /// # Examples
    /// ```rust
    /// use magpie::othello::Bitboard;
    ///
    /// let b: Bitboard = u64::from(u32::MAX).into();
    /// assert_eq!(b.hot_bits().len(), 32);
    ///  ```
    #[inline]
    pub fn hot_bits(self) -> impl ExactSizeIterator<Item = Position> {
        HotBits { bitboard: self }
    }
}

#[derive(Clone, Debug)]
struct HotBits {
    bitboard: Bitboard,
}

impl ExactSizeIterator for HotBits {}

impl Iterator for HotBits {
    type Item = Position;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let raw = self.bitboard.raw();
        if raw == 0 {
            None
        } else {
            let position = raw.isolate_lowest_one();
            self.bitboard &= raw.wrapping_sub(1);

            Some(Position::new_unchecked(position))
        }
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.bitboard.count_set().into();
        (len, Some(len))
    }
}

impl From<u64> for Bitboard {
    #[inline]
    fn from(bitboard: u64) -> Self {
        Bitboard(bitboard)
    }
}

impl From<Bitboard> for u64 {
    #[inline]
    fn from(bitboard: Bitboard) -> Self {
        bitboard.0
    }
}
