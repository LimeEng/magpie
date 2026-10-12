use crate::othello::{Bitboard, Position};
use std::{
    cmp::Ordering,
    ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Shl, Shr},
};

// =====[ Comparison with u64 ]=====

impl PartialEq<u64> for Position {
    #[inline]
    fn eq(&self, other: &u64) -> bool {
        self.0 == *other
    }
}

impl PartialOrd<u64> for Position {
    #[inline]
    fn partial_cmp(&self, other: &u64) -> Option<Ordering> {
        self.0.partial_cmp(other)
    }
}

// =====[ Position OP u64 => Bitboard ]=====

impl BitAnd<u64> for Position {
    type Output = Bitboard;
    #[inline]
    fn bitand(self, rhs: u64) -> Bitboard {
        Bitboard::from(self.0 & rhs)
    }
}

impl BitOr<u64> for Position {
    type Output = Bitboard;
    #[inline]
    fn bitor(self, rhs: u64) -> Bitboard {
        Bitboard::from(self.0 | rhs)
    }
}

impl BitXor<u64> for Position {
    type Output = Bitboard;
    #[inline]
    fn bitxor(self, rhs: u64) -> Bitboard {
        Bitboard::from(self.0 ^ rhs)
    }
}

// =====[ u64 OP Position ]=====

impl BitAnd<Position> for u64 {
    type Output = Bitboard;
    #[inline]
    fn bitand(self, rhs: Position) -> Bitboard {
        Bitboard::from(self & rhs.0)
    }
}

impl BitOr<Position> for u64 {
    type Output = Bitboard;
    #[inline]
    fn bitor(self, rhs: Position) -> Bitboard {
        Bitboard::from(self | rhs.0)
    }
}

impl BitXor<Position> for u64 {
    type Output = Bitboard;
    #[inline]
    fn bitxor(self, rhs: Position) -> Bitboard {
        Bitboard::from(self ^ rhs.0)
    }
}

impl BitAndAssign<Position> for u64 {
    #[inline]
    fn bitand_assign(&mut self, rhs: Position) {
        *self &= rhs.0;
    }
}

impl BitOrAssign<Position> for u64 {
    #[inline]
    fn bitor_assign(&mut self, rhs: Position) {
        *self |= rhs.0;
    }
}

impl BitXorAssign<Position> for u64 {
    #[inline]
    fn bitxor_assign(&mut self, rhs: Position) {
        *self ^= rhs.0;
    }
}

impl PartialEq<Position> for u64 {
    #[inline]
    fn eq(&self, other: &Position) -> bool {
        *self == other.0
    }
}

impl PartialOrd<Position> for u64 {
    #[inline]
    fn partial_cmp(&self, other: &Position) -> Option<Ordering> {
        self.partial_cmp(&other.0)
    }
}

// =====[ Shift operations ]=====

macro_rules! impl_shifts {
    ($($t:ty),+) => {$(
        impl Shl<$t> for Position {
            type Output = Bitboard;
            #[inline]
            fn shl(self, rhs: $t) -> Bitboard {
                Bitboard::from(self.0 << rhs)
            }
        }

        impl Shr<$t> for Position {
            type Output = Bitboard;
            #[inline]
            fn shr(self, rhs: $t) -> Bitboard {
                Bitboard::from(self.0 >> rhs)
            }
        }
    )+};
}

impl_shifts!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize
);
