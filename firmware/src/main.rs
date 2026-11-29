#![no_std]
#![no_main]

mod leds;
mod themes;
mod types;

use embassy_executor::Spawner;
use embassy_rp::bind_interrupts;
use embassy_rp::gpio::{Input, Pull};
use embassy_rp::peripherals::{DMA_CH0, PIO0, USB};
use embassy_rp::pio::{self, Pio};
use embassy_rp::pio_programs::ws2812::{PioWs2812, PioWs2812Program};
use embassy_rp::usb::{self, Driver};
use embassy_time::{Duration, Instant, Ticker};
use log::info;

use crate::leds::LEDs;

bind_interrupts!(struct Irqs {
    PIO0_IRQ_0 => pio::InterruptHandler<PIO0>;
    USBCTRL_IRQ => usb::InterruptHandler<USB>;
    DMA_IRQ_0 => embassy_rp::dma::InterruptHandler<DMA_CH0>;
});

#[embassy_executor::task]
async fn logger_task(driver: Driver<'static, USB>) {
    embassy_usb_logger::run!(1024, log::LevelFilter::Info, driver);
}

const LONG_PRESS: Duration = Duration::from_millis(650);

enum ButtonState {
    Realeased,
    Pressed(Instant),
    LongPressed(Instant),
}

#[embassy_executor::main]
async fn main(spawner: Spawner) -> ! {
    let p = embassy_rp::init(Default::default());

    let driver = Driver::new(p.USB, Irqs);
    spawner.spawn(logger_task(driver).unwrap());

    info!("booting");

    let Pio {
        mut common, sm0, ..
    } = Pio::new(p.PIO0, Irqs);

    let mut leds = LEDs::new();

    let program = PioWs2812Program::new(&mut common);
    let mut ws2812 = PioWs2812::new(&mut common, sm0, p.DMA_CH0, Irqs, p.PIN_10, &program);

    let button = Input::new(p.PIN_11, Pull::Up);
    let mut button_state = ButtonState::Realeased;

    let mut ticker = Ticker::every(Duration::from_millis(10));
    loop {
        button_state = match (button_state, button.is_low()) {
            (ButtonState::Realeased, true) => ButtonState::Pressed(Instant::now()),
            (ButtonState::Pressed(start), true) if start.elapsed() >= LONG_PRESS => {
                leds.change_brightness();
                ButtonState::LongPressed(Instant::now())
            }
            (ButtonState::LongPressed(start), true) if start.elapsed() >= LONG_PRESS => {
                leds.change_brightness();
                ButtonState::LongPressed(Instant::now())
            }
            (ButtonState::Pressed(_), false) => {
                leds.change_theme();
                ButtonState::Realeased
            }
            (ButtonState::LongPressed(_), false) => ButtonState::Realeased,
            (state, _) => state,
        };

        ws2812.write(&leds.render()).await;
        ticker.next().await;
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
