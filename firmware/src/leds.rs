use smart_leds::{brightness, gamma};

use crate::{
    themes::{CandyCane, RainbowWave, Snowfall, Twinkling, Wheel},
    types::{
        BOTTOM_LOGICAL, BOTTOM_RUN_PHYSICAL, MIDDLE_LONG, MIDDLE_SHORT, SPLIT_LEFT_LOGICAL,
        SPLIT_LEFT_PHYSICAL, SPLIT_RIGHT_LOGICAL, SPLIT_RIGHT_PHYSICAL, STAR, TOP, Tree, new_tree,
    },
};

enum Theme {
    RedAndGreen(Twinkling),
    MutliColour(Twinkling),
    Wheel(Wheel),
    RainbowWave(RainbowWave),
    CandyCane(CandyCane),
    Snowfall(Snowfall),
}

impl Theme {
    fn mutate(&mut self, data: &mut Tree) {
        match self {
            Theme::RedAndGreen(t) => t.mutate(data),
            Theme::MutliColour(t) => t.mutate(data),
            Theme::Wheel(t) => t.mutate(data),
            Theme::RainbowWave(t) => t.mutate(data),
            Theme::CandyCane(t) => t.mutate(data),
            Theme::Snowfall(t) => t.mutate(data),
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
    data: Tree,
    brightness: Brightness,
    theme: Theme,
}

impl LEDs {
    pub fn new() -> LEDs {
        LEDs {
            data: new_tree(),
            brightness: Brightness::High,
            theme: Theme::RedAndGreen(Twinkling::new_red_and_green()),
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
            Theme::RedAndGreen(_) => Theme::MutliColour(Twinkling::new_multi_colour()),
            Theme::MutliColour(_) => Theme::Wheel(Wheel::new()),
            Theme::Wheel(_) => Theme::RainbowWave(RainbowWave::new()),
            Theme::RainbowWave(_) => Theme::CandyCane(CandyCane::new()),
            Theme::CandyCane(_) => Theme::Snowfall(Snowfall::new()),
            Theme::Snowfall(_) => Theme::RedAndGreen(Twinkling::new_red_and_green()),
        }
    }

    pub fn render(&mut self) -> Tree {
        self.theme.mutate(&mut self.data);

        let mut adjusted = brightness(
            gamma(self.data.into_iter()),
            brightness_value(&self.brightness),
        );

        let collected = core::array::from_fn(|_| adjusted.next().unwrap());

        transpose(&collected)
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

// transpose takes a logical representation of the leds in
// nice contiguous blocks per row from left to right and converts
// them to the more messy physical layout
fn transpose(data: &Tree) -> Tree {
    let mut out = new_tree();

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
