use core::ops::RangeInclusive;

use smart_leds::RGB8;

pub const NUM_LEDS: usize = 34;

pub const BOTTOM_LOGICAL: RangeInclusive<usize> = 0..=9;
pub const SPLIT_LOGICAL: RangeInclusive<usize> = 10..=13;
pub const SPLIT_LEFT_LOGICAL: RangeInclusive<usize> = 10..=11;
pub const SPLIT_RIGHT_LOGICAL: RangeInclusive<usize> = 12..=13;

pub const SPLIT_RIGHT_PHYSICAL: RangeInclusive<usize> = 0..=1;
pub const SPLIT_LEFT_PHYSICAL: RangeInclusive<usize> = 12..=13;
pub const BOTTOM_RUN_PHYSICAL: RangeInclusive<usize> = 2..=11;

pub const MIDDLE_LONG: RangeInclusive<usize> = 14..=20;
pub const MIDDLE_SHORT: RangeInclusive<usize> = 21..=26;
pub const TOP: RangeInclusive<usize> = 27..=32;
pub const STAR: usize = 33;

pub type Tree = [RGB8; NUM_LEDS];

pub fn new_tree() -> Tree {
    [RGB8::default(); NUM_LEDS]
}
