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

        self.data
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
