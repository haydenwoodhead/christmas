use core::ops::RangeInclusive;

use smart_leds::{RGB8, brightness, gamma};

pub const NUM_LEDS: usize = 34;

enum Theme {
    Red(StaticTheme),
    Green(StaticTheme),
    Blue(StaticTheme),
}

impl Theme {
    fn mutate(&mut self, data: &mut [RGB8; NUM_LEDS]) {
        match self {
            Theme::Red(static_theme) => static_theme.mutate(data),
            Theme::Green(static_theme) => static_theme.mutate(data),
            Theme::Blue(static_theme) => static_theme.mutate(data),
        }
    }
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
            theme: Theme::Red(StaticTheme::new(RGB8::new(255, 0, 0))),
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
            Theme::Red(_) => Theme::Blue(StaticTheme::new(RGB8::new(0, 0, 255))),
            Theme::Blue(_) => Theme::Green(StaticTheme::new(RGB8::new(0, 255, 0))),
            Theme::Green(_) => Theme::Red(StaticTheme::new(RGB8::new(255, 0, 0))),
        }
    }

    pub fn render(&mut self) -> [RGB8; NUM_LEDS] {
        self.theme.mutate(&mut self.data);

        let mut adjusted = brightness(
            gamma(self.data.into_iter()),
            brightness_value(&self.brightness),
        );

        self.data = core::array::from_fn(|_| adjusted.next().unwrap());

        transpose(&self.data)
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

struct StaticTheme {
    colour: RGB8,
}

impl StaticTheme {
    fn new(colour: RGB8) -> Self {
        Self { colour }
    }

    fn mutate(&mut self, data: &mut [RGB8; NUM_LEDS]) {
        for led in data.iter_mut() {
            *led = self.colour;
        }
    }
}
