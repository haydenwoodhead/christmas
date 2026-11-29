use embassy_rp::clocks::RoscRng;
use heapless::Vec;
use smart_leds::{
    RGB8,
    colors::{BLUE, GOLD, GREEN, PURPLE, RED},
};

use crate::types::{NUM_LEDS, Tree};

#[derive(Clone, Copy)]
enum Direction {
    Up,
    Down,
}

#[derive(Clone, Copy)]
struct Twinkle {
    idx: usize,
    direction: Direction,
    iterations: u8,
}

impl Twinkle {
    fn new(idx: usize) -> Twinkle {
        Self {
            idx,
            direction: Direction::Down,
            iterations: 0,
        }
    }

    fn reset(&mut self, idx: usize) {
        self.idx = idx;
        self.direction = Direction::Down;
        self.iterations = 0;
    }
}

pub struct Twinkling {
    color_fn: fn(usize) -> RGB8,
    twinkles: Vec<Twinkle, 6>,
    since_last_new_twinkle: u8,
}

const FADE_ITERATIONS: u8 = 55;
const FADE_STEP: u8 = 3;
const MIN_BRIGHTNESS: u8 = 255 - FADE_ITERATIONS * FADE_STEP;

impl Twinkling {
    fn new(color_fn: fn(usize) -> RGB8) -> Self {
        Self {
            color_fn,
            twinkles: Vec::new(),
            since_last_new_twinkle: 0,
        }
    }

    pub fn new_red_and_green() -> Self {
        let color_fn = |idx: usize| {
            if idx == NUM_LEDS - 1 {
                // we want a gold star
                GOLD
            } else if idx.is_multiple_of(2) {
                RED
            } else {
                GREEN
            }
        };

        Self::new(color_fn)
    }

    pub fn new_multi_colour() -> Self {
        let color_fn = |idx: usize| {
            const COLOURS: [RGB8; 4] = [BLUE, RED, GOLD, GREEN];

            if idx == NUM_LEDS - 1 {
                PURPLE
            } else {
                COLOURS[idx % COLOURS.len()]
            }
        };

        Self::new(color_fn)
    }

    fn random_unused_idx(&self) -> usize {
        loop {
            let idx = (RoscRng::next_u8() % 33) as usize;
            if !self.twinkles.iter().any(|t| t.idx == idx) {
                return idx;
            }
        }
    }

    pub fn mutate(&mut self, data: &mut Tree) {
        // stagger new twinkles at startup
        if self.since_last_new_twinkle >= 20 && !self.twinkles.is_full() {
            let idx = self.random_unused_idx();
            let _ = self.twinkles.push(Twinkle::new(idx));
            self.since_last_new_twinkle = 0;
        }
        self.since_last_new_twinkle = self.since_last_new_twinkle.saturating_add(1);

        for (idx, led) in data.iter_mut().enumerate() {
            *led = (self.color_fn)(idx);
        }

        for i in 0..self.twinkles.len() {
            let twinkle = self.twinkles[i];
            let level = match twinkle.direction {
                Direction::Down => 255 - twinkle.iterations * FADE_STEP,
                Direction::Up => MIN_BRIGHTNESS + twinkle.iterations * FADE_STEP,
            };
            apply_brightness(&mut data[twinkle.idx], level);

            if twinkle.iterations >= FADE_ITERATIONS {
                match twinkle.direction {
                    Direction::Down => {
                        self.twinkles[i].direction = Direction::Up;
                        self.twinkles[i].iterations = 0;
                    }
                    Direction::Up => {
                        let new_idx = self.random_unused_idx();
                        self.twinkles[i].reset(new_idx);
                    }
                }
            } else {
                self.twinkles[i].iterations += 1;
            }
        }
    }
}

fn apply_brightness(led: &mut RGB8, brightness: u8) {
    led.r = ((led.r as u16 * (brightness as u16 + 1)) / 256) as u8;
    led.g = ((led.g as u16 * (brightness as u16 + 1)) / 256) as u8;
    led.b = ((led.b as u16 * (brightness as u16 + 1)) / 256) as u8;
}

pub struct Wheel {
    pos: f32,
}

impl Wheel {
    pub fn new() -> Self {
        Self { pos: 0.0 }
    }

    pub fn mutate(&mut self, data: &mut Tree) {
        let colour = wheel(self.pos as u8);

        for led in data.iter_mut() {
            *led = colour;
        }

        self.pos += 0.125;
        if self.pos >= 255.0 {
            self.pos = 0.0
        }
    }
}

// wheel shamelessly copied from the embassy rs example
fn wheel(mut wheel_pos: u8) -> RGB8 {
    wheel_pos = 255 - wheel_pos;
    if wheel_pos < 85 {
        return (255 - wheel_pos * 3, 0, wheel_pos * 3).into();
    }
    if wheel_pos < 170 {
        wheel_pos -= 85;
        return (0, wheel_pos * 3, 255 - wheel_pos * 3).into();
    }
    wheel_pos -= 170;
    (wheel_pos * 3, 255 - wheel_pos * 3, 0).into()
}
