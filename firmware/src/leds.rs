use core::ops::RangeInclusive;

use smart_leds::{RGB8, brightness, gamma};

pub const NUM_LEDS: usize = 34;

enum Theme {
    Red,
    Blue,
    Green,
}

enum Brightness {
    Low,
    Medium,
    High,
    Max,
}

pub struct LEDs {
    data: [RGB8; NUM_LEDS],
    brightness: Brightness,
    theme: Theme,
}

impl LEDs {
    pub fn new() -> LEDs {
        LEDs {
            data: [RGB8::default(); NUM_LEDS],
            brightness: Brightness::High,
            theme: Theme::Red,
        }
    }
}

impl LEDs {
    pub fn change_brightness(&mut self) {
        self.brightness = match self.brightness {
            Brightness::Low => Brightness::Medium,
            Brightness::Medium => Brightness::High,
            Brightness::High => Brightness::Max,
            Brightness::Max => Brightness::Low,
        }
    }

    pub fn change_theme(&mut self) {
        self.theme = match self.theme {
            Theme::Red => Theme::Blue,
            Theme::Blue => Theme::Green,
            Theme::Green => Theme::Red,
        }
    }

    pub fn render(&mut self) -> [RGB8; NUM_LEDS] {
        match self.theme {
            Theme::Red => all_red(&mut self.data),
            Theme::Blue => all_blue(&mut self.data),
            Theme::Green => all_green(&mut self.data),
        };

        let mut adjusted = brightness(
            gamma(self.data.into_iter()),
            brightness_value(&self.brightness),
        );

        self.data = core::array::from_fn(|_| adjusted.next().unwrap());

        transpose(&self.data)
    }
}

fn all_red(data: &mut [RGB8; NUM_LEDS]) {
    for led in data.iter_mut() {
        led.r = 255;
        led.b = 0;
        led.g = 0;
    }
}

fn all_blue(data: &mut [RGB8; NUM_LEDS]) {
    for led in data.iter_mut() {
        led.r = 0;
        led.b = 255;
        led.g = 0;
    }
}

fn all_green(data: &mut [RGB8; NUM_LEDS]) {
    for led in data.iter_mut() {
        led.r = 0;
        led.b = 0;
        led.g = 255;
    }
}

fn brightness_value(b: &Brightness) -> u8 {
    match b {
        Brightness::Low => 64,
        Brightness::Medium => 128,
        Brightness::High => 192,
        Brightness::Max => 255,
    }
}

const BOTTOM_LOGICAL: RangeInclusive<usize> = 0..=9;
const SPLIT_LOGICAL: RangeInclusive<usize> = 10..=13;
const SPLIT_LEFT_LOGICAL: RangeInclusive<usize> = 10..=11;
const SPLIT_RIGHT_LOGICAL: RangeInclusive<usize> = 12..=13;

const SPLIT_RIGHT_PHYSICAL: RangeInclusive<usize> = 0..=1;
const SPLIT_LEFT_PHYSICAL: RangeInclusive<usize> = 12..=13;
const BOTTOM_RUN_PHYSICAL: RangeInclusive<usize> = 2..=11;

const MIDDLE_LONG: RangeInclusive<usize> = 14..=20;
const MIDDLE_SHORT: RangeInclusive<usize> = 21..=26;
const TOP: RangeInclusive<usize> = 27..=32;
const STAR: usize = 33;

// transpose takes a logical representation of the leds in
// nice contiguous blocks per row from left to right and converts
// them to the more messy physical layout
fn transpose(data: &[RGB8; NUM_LEDS]) -> [RGB8; NUM_LEDS] {
    let mut out = [RGB8::default(); NUM_LEDS];

    // these are the first two physical leds to the right of the user button
    out[SPLIT_RIGHT_PHYSICAL].copy_from_slice(&data[SPLIT_RIGHT_LOGICAL]);

    // this is the bottom run but we actually flow from right to left physically
    // so we need to reverse
    out[BOTTOM_RUN_PHYSICAL].copy_from_slice(&data[BOTTOM_LOGICAL]);
    out[BOTTOM_RUN_PHYSICAL].reverse();

    // now we're back up to the left side of the split run
    out[SPLIT_LEFT_PHYSICAL].copy_from_slice(&data[SPLIT_LEFT_LOGICAL]);

    // the longer middle row doesn't need any shenanigans
    out[MIDDLE_LONG].copy_from_slice(&data[MIDDLE_LONG]);

    // middle short also needs reversing
    out[MIDDLE_SHORT].copy_from_slice(&data[MIDDLE_SHORT]);
    out[MIDDLE_SHORT].reverse();

    // nothing fancy for the top row
    out[TOP].copy_from_slice(&data[TOP]);

    // or the star
    out[STAR] = data[STAR];

    out
}
