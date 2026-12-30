# RustySeatalk

Parses and generates Seatalk messages in Rust. Extracted from [RuMaMu](https://github.com/arnegue/RuMaMu).

* `seatalk`: one `SentenceXX` per Seatalk message ID, all implementing `SeatalkMessage`
* `ship_data_traits`: message-independent access to the values (e.g. `WaterDepth`)
* `helper`: units and unit conversion

## Supported datagrams

The last two columns show whether a datagram was tested with a real Raymarine device: received from it, or
transmitted to it. An empty cell means not tested yet.

| ID | Datagram                        | Description                                                       | Reception tested | Transmission tested |
|----|---------------------------------|-------------------------------------------------------------------|------------------|---------------------|
| 00 | `00 02 YZ XX XX`                | Depth below transducer                                            |                  |                     |
| 01 | `01 05 XX XX XX XX XX XX`       | Equipment ID, sent at power on                                    |                  |                     |
| 10 | `10 01 XX YY`                   | Apparent wind angle                                               |                  |                     |
| 11 | `11 01 XX 0Y`                   | Apparent wind speed                                               |                  |                     |
| 20 | `20 01 XX XX`                   | Speed through water                                               |                  |                     |
| 21 | `21 02 XX XX 0X`                | Trip mileage                                                      |                  |                     |
| 22 | `22 02 XX XX 00`                | Total mileage                                                     |                  |                     |
| 23 | `23 Z1 XX YY`                   | Water temperature (ST50)                                          |                  |                     |
| 24 | `24 02 00 00 XX`                | Display units for mileage and speed                               |                  |                     |
| 25 | `25 Z4 XX YY UU VV AW`          | Total and trip log                                                |                  |                     |
| 26 | `26 04 XX XX YY YY DE`          | Speed through water, current and average (only current is parsed) |                  |                     |
| 27 | `27 01 XX XX`                   | Water temperature                                                 |                  |                     |
| 30 | `30 00 0X`                      | Set lamp intensity                                                |                  |                     |
| 36 | `36 00 01`                      | Cancel MOB (Man Over Board)                                       |                  |                     |
| 38 | `38 X1 YY yy`                   | CodeLock data                                                     |                  |                     |
| 50 | `50 Z2 XX YY YY`                | Latitude, filtered                                                |                  |                     |
| 51 | `51 Z2 XX YY YY`                | Longitude, filtered                                               |                  |                     |
| 52 | `52 01 XX XX`                   | Speed over ground                                                 |                  |                     |
| 53 | `53 U0 VW`                      | Course over ground                                                |                  |                     |
| 54 | `54 T1 RS HH`                   | GMT time                                                          |                  |                     |
| 55 | `55 X1 YY yy`                   | Keystroke on GPS unit                                             |                  |                     |
| 56 | `56 M1 DD YY`                   | Date                                                              |                  |                     |
| 57 | `57 S0 DD`                      | Satellite info                                                    |                  |                     |
| 58 | `58 Z5 LA XX YY LO QQ RR`       | Position, unfiltered                                              |                  |                     |
| 59 | `59 22 SS MM XH`                | Set countdown timer                                               |                  |                     |
| 61 | `61 03 03 00 00 00`             | Initialization of E-80 multifunction display                      |                  |                     |
| 65 | `65 00 02`                      | Select fathom as depth display unit                               |                  |                     |
| 66 | `66 00 XY`                      | Wind alarm                                                        |                  |                     |
| 68 | `68 X1 01 00`                   | Alarm acknowledgment keystroke                                    |                  |                     |
| 6C | `6C 05 XX XX XX XX XX XX`       | Second equipment ID, follows 01                                   |                  |                     |
| 6E | `6E 07 00 00 00 00 00 00 00 00` | MOB (Man Over Board)                                              |                  |                     |
| 80 | `80 00 0X`                      | Set lamp intensity                                                |                  |                     |
| 81 | `81 01 00 00`                   | Course computer setup, when going past USER CAL                   |                  |                     |
| 81 | `81 00 00`                      | Course computer setup finished                                    |                  |                     |
| 82 | `82 05 XX xx YY yy ZZ zz`       | Target waypoint name                                              |                  |                     |
| 86 | `86 X1 YY yy`                   | Keystroke on remote control or autopilot                          |                  |                     |
| 87 | `87 00 0X`                      | Set response level                                                |                  |                     |
| 90 | `90 00 XX`                      | Device identification                                             |                  |                     |
| 91 | `91 00 0X`                      | Set rudder gain                                                   |                  |                     |
| 93 | `93 00 00`                      | Enter autopilot setup                                             |                  |                     |
| 99 | `99 00 XX`                      | Compass variation                                                 |                  |                     |
| A4 | `A4 02 00 00 00`                | Broadcast query to identify all devices                           |                  |                     |
| A4 | `A4 06 00 00 00 00 00`          | Termination of device identification                              |                  |                     |
| A4 | `A4 12 II VV WW`                | Device answers identification query                               |                  |                     |

## Usage

```rust
use rusty_seatalk::seatalk::{
    seatalk::{SeatalkMessage, MAX_SEATALK_LENGTH},
    seatalk_00::Sentence00,
};
use rusty_seatalk::ship_data_traits::WaterDepth;

let mut buffer = [0u8; MAX_SEATALK_LENGTH];
buffer[..5].copy_from_slice(&[0x00, 0x02, 0x00, 0xDB, 0x02]);

if let Ok(sentence) = Sentence00::parse_seatalk_data(buffer, Sentence00::LENGTH) {
    println!("Depth: {} cm", sentence.get_depth_cm());
}
```

## Test

`cargo test`

## Embedded

The crate is `no_std`, needs no allocator and has no dependencies:
`cargo build --target thumbv7em-none-eabihf`
