use embassy_rp::clocks::RoscRng;
use heapless::Vec;
use smart_leds::{
    RGB8,
    colors::{BLUE, GOLD, GREEN, PURPLE, RED, WHITE},
};

use crate::types::{
    BOTTOM_LOGICAL, MIDDLE_LONG, MIDDLE_SHORT, NUM_LEDS, SPLIT_LOGICAL, STAR, TOP, Tree,
};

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
    pos: u8,
    ticks: u8,
}

impl Wheel {
    pub fn new() -> Self {
        Self { pos: 0, ticks: 0 }
    }

    pub fn mutate(&mut self, data: &mut Tree) {
        let colour = wheel(self.pos);

        for led in data.iter_mut() {
            *led = colour;
        }

        self.ticks += 1;
        if self.ticks >= 8 {
            self.pos = self.pos.wrapping_add(1);
            self.ticks = 0;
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

// and the ones below here are fully AI generated with
// "Add a couple more cool themes"

pub struct RainbowWave {
    pos: u16,
}

impl RainbowWave {
    pub fn new() -> Self {
        Self { pos: 0 }
    }

    pub fn mutate(&mut self, data: &mut Tree) {
        let base = (self.pos >> 2) as u8;
        let rows = [
            BOTTOM_LOGICAL,
            SPLIT_LOGICAL,
            MIDDLE_LONG,
            MIDDLE_SHORT,
            TOP,
            STAR..=STAR,
        ];

        for (row_idx, range) in rows.into_iter().enumerate() {
            let colour = wheel(base.wrapping_sub((row_idx as u8) * 42));
            for led in &mut data[range] {
                *led = colour;
            }
        }

        self.pos = self.pos.wrapping_add(1);
    }
}

pub struct CandyCane {
    ticks: u8,
    offset: usize,
}

impl CandyCane {
    pub fn new() -> Self {
        Self {
            ticks: 0,
            offset: 0,
        }
    }

    pub fn mutate(&mut self, data: &mut Tree) {
        for (idx, led) in data.iter_mut().enumerate() {
            if idx == STAR {
                *led = GOLD;
            } else if ((idx + self.offset) / 2).is_multiple_of(2) {
                *led = RED;
            } else {
                *led = WHITE;
            }
        }

        self.ticks += 1;
        if self.ticks >= 15 {
            self.ticks = 0;
            self.offset = (self.offset + 1) % 4;
        }
    }
}

pub struct Snowfall {
    sparkles: [u8; NUM_LEDS],
    ticks: u8,
}

impl Snowfall {
    pub fn new() -> Self {
        Self {
            sparkles: [0; NUM_LEDS],
            ticks: 0,
        }
    }

    pub fn mutate(&mut self, data: &mut Tree) {
        const ICE_BLUE: RGB8 = RGB8::new(20, 80, 220);
        const SNOW_WHITE: RGB8 = RGB8::new(220, 235, 255);

        self.ticks += 1;
        if self.ticks >= 12 {
            self.ticks = 0;
            let idx = (RoscRng::next_u8() as usize) % STAR;
            self.sparkles[idx] = 255;
        }

        for (idx, led) in data.iter_mut().enumerate() {
            if idx == STAR {
                *led = SNOW_WHITE;
            } else {
                *led = lerp_rgb(ICE_BLUE, SNOW_WHITE, self.sparkles[idx]);
                self.sparkles[idx] = self.sparkles[idx].saturating_sub(3);
            }
        }
    }
}

fn lerp_rgb(a: RGB8, b: RGB8, t: u8) -> RGB8 {
    let mix = |x: u8, y: u8| -> u8 {
        let x = x as u16;
        let y = y as u16;
        let t = t as u16;
        ((x * (255 - t) + y * t) / 255) as u8
    };
    RGB8::new(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b))
}
