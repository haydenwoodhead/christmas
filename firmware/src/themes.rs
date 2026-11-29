use embassy_rp::clocks::RoscRng;
use heapless::Vec;
use smart_leds::RGB8;

use crate::types::Tree;

pub struct StaticTheme {
    colour: RGB8,
}

impl StaticTheme {
    pub fn new(colour: RGB8) -> Self {
        Self { colour }
    }

    pub fn mutate(&mut self, data: &mut Tree) {
        for led in data.iter_mut() {
            *led = self.colour;
        }
    }
}

const GOLD: RGB8 = RGB8::new(255, 200, 0);
const RED: RGB8 = RGB8::new(255, 0, 0);
const GREEN: RGB8 = RGB8::new(0, 255, 0);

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

pub struct RedAndGreen {
    twinkles: Vec<Twinkle, 6>,
    iterations_since_last_new_twinkle: u8,
}

const FADE_ITERATIONS: u8 = 60;
const FADE_STEP: u8 = 3;
const MIN_BRIGHTNESS: u8 = 255 - FADE_ITERATIONS * FADE_STEP;

impl RedAndGreen {
    pub fn new() -> Self {
        Self {
            twinkles: Vec::new(),
            iterations_since_last_new_twinkle: 0,
        }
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
        if self.iterations_since_last_new_twinkle >= 20 && !self.twinkles.is_full() {
            let idx = self.random_unused_idx();
            let _ = self.twinkles.push(Twinkle::new(idx));
            self.iterations_since_last_new_twinkle = 0;
        }
        self.iterations_since_last_new_twinkle =
            self.iterations_since_last_new_twinkle.saturating_add(1);

        let len = data.len();
        for (idx, led) in data.iter_mut().enumerate() {
            *led = if idx == len - 1 {
                // we want a gold star
                GOLD
            } else if idx % 2 == 0 {
                RED
            } else {
                GREEN
            };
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

struct Wheel {}

impl Wheel {
    fn new() -> Self {
        Self {}
    }

    pub fn mutate(&mut self, data: &mut Tree) {
        for led in data.iter_mut() {
            *led = self.colour;
        }
    }
}
