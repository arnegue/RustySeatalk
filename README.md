# RustySeatalk

Parses and generates Seatalk messages in Rust. Extracted from [RuMaMu](https://github.com/arnegue/RuMaMu).

* `seatalk`: one `SentenceXX` per Seatalk message ID, all implementing `SeatalkMessage`
* `ship_data_traits`: message-independent access to the values (e.g. `WaterDepth`)
* `helper`: units and unit conversion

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

## Known limitation

The crate itself is `no_std`, but its dependency `bimap` is used with `std`. It therefore does not
build for bare-metal targets such as `thumbv7em-none-eabihf` yet.
