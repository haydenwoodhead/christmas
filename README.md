# Christmas Tree Dev Board

What is this? Well it's a novelty [RP2040](https://www.raspberrypi.com/products/rp2040/) shaped like a Christmas tree. I built this as a gift for friends and colleagues. It comes with firmware preinstalled, but you could write something custom yourself. 

With the default firmware a long press of the gold button changes brightness and a single click changes theme.

It comes with several Christmasy themes:
- Red and green traditional Christmas tree decoration
- More colours 
- Colour shifting 
- Some sort of rainbow wave
- Seizure inducing candy cane
- Snowfall

## Making it your own

![](./board-pinout.svg)

To load your own code push and hold the `BOOT` button while connecting the tree with a cable to your computer. Release the button once connected.

I'd recommend taking a look at the official [Raspberry Pi MicroPython getting started guide](https://www.raspberrypi.com/documentation/microcontrollers/micropython.html#what-is-micropython). The two biggest things you need to know are LEDS are on GPIO10 and the button is on GPIO11. The `USER` button on GPIO11 is active low. You could also solder your own GPIO headers to add external buttons or whatever.

## Ordering one yourself

Not my friend? I ordered this, including assembly, from [JLCPCB](https://jlcpcb.com/?from=RTHQCTFBMKCLCQPHDHD) using the files in `hardware/production`.

Merry Christmas!

