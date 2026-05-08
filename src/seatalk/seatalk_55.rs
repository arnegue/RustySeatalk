use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use bimap::BiMap;
use core::marker::Sized;
use core::result::Result;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum Key {
    M1,
    M10,
    P1,
    P10,
    P1M1,
    M1M10,
    P1P10,
    P10M10,
    M1GT1S,
    M10GT1S,
    P1GT1S,
    P10GT1S,
    P1M1GT1S,
    M1M10GT1S,
    P1P10GT1S,
    P10M10GT1S,
    Auto,
    Standby,
    Track,
    Display,
    StandbyAuto,
    AutoGT1S,
    StandbyGT1S,
    TrackGT1S,
    DisplayGT1S,
    StandbyAutoGT1S,
    M1Auto,
    M10Auto,
    P1Auto,
    P10Auto,
    P10M10Auto,
    M1AutoGT1S,
    M10AutoGT1S,
    P1AutoGT1S,
    P10AutoGT1S,
    P10M10AutoGT1S,
    M1Resp,
    P1Resp,
    P1M1Resp,
    P1M1RudderGain,
    M1Repeat,
    P1Repeat,
    M10Repeat,
    P10Repeat,
    M1M10PortTack,
    P1P10StbTack,
    P1M1_P10M10Released,
}

pub struct Sentence55 {
    pub increment_decrement: u8,
    pub key: Key,
}

/*
 55  X1  YY  yy  TRACK keystroke on GPS unit
*/

impl SeatalkMessage for Sentence55 {
    const ID: u8 = 0x55;
    const LENGTH: usize = 4;

    fn parse_seatalk_data(
        buffer: [u8; MAX_SEATALK_LENGTH],
        message_length: usize,
    ) -> Result<Self, ParseError>
    where
        Self: Sized,
    {
        if buffer[0] != Self::ID {
            return Err(ParseError::WrongID);
        } else if message_length != Self::LENGTH {
            return Err(ParseError::WrongLength);
        }

        let increment_decrement = buffer[1] >> 4;
        let map = Self::create_key_map();
        let data = [buffer[2], buffer[3]];

        match map.get_by_left(&data) {
            Some(key) => Ok(Sentence55 {
                increment_decrement,
                key: *key,
            }),
            None => Err(ParseError::UnexpectedData),
        }
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let map = Self::create_key_map();
        let bytes = map.get_by_right(&self.key).unwrap();

        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (self.increment_decrement << 4) | (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = bytes[0];
        return_buffer[3] = bytes[1];
        return_buffer
    }
}

impl Sentence55 {
    fn create_key_map() -> BiMap<[u8; 2], Key> {
        let mut key_map = BiMap::new();
        key_map.insert([0x05, 0xFA], Key::M1);
        key_map.insert([0x06, 0xF9], Key::M10);
        key_map.insert([0x07, 0xF8], Key::P1);
        key_map.insert([0x08, 0xF7], Key::P10);
        key_map.insert([0x20, 0xDF], Key::P1M1);
        key_map.insert([0x21, 0xDE], Key::M1M10);
        key_map.insert([0x22, 0xDD], Key::P1P10);
        key_map.insert([0x28, 0xD7], Key::P10M10);
        key_map.insert([0x45, 0xBA], Key::M1GT1S);
        key_map.insert([0x46, 0xB9], Key::M10GT1S);
        key_map.insert([0x47, 0xB8], Key::P1GT1S);
        key_map.insert([0x48, 0xB7], Key::P10GT1S);
        key_map.insert([0x60, 0xDF], Key::P1M1GT1S);
        key_map.insert([0x61, 0x9E], Key::M1M10GT1S);
        key_map.insert([0x62, 0x9D], Key::P1P10GT1S);
        key_map.insert([0x64, 0x9B], Key::P10M10GT1S);
        key_map.insert([0x01, 0xFE], Key::Auto);
        key_map.insert([0x02, 0xFD], Key::Standby);
        key_map.insert([0x03, 0xFC], Key::Track);
        key_map.insert([0x04, 0xFB], Key::Display);
        key_map.insert([0x05, 0xFA], Key::M1Auto);
        key_map.insert([0x06, 0xF9], Key::M10Auto);
        key_map.insert([0x07, 0xF8], Key::P1Auto);
        key_map.insert([0x08, 0xF7], Key::P10Auto);
        key_map.insert([0x09, 0xF6], Key::M1Resp);
        key_map.insert([0x0A, 0xF5], Key::P1Resp);
        key_map.insert([0x21, 0xDE], Key::M1M10PortTack);
        key_map.insert([0x22, 0xDD], Key::P1P10StbTack);
        key_map.insert([0x23, 0xDC], Key::StandbyAuto);
        key_map.insert([0x28, 0xD7], Key::P10M10Auto);
        key_map.insert([0x2E, 0xD1], Key::P1M1Resp);
        key_map.insert([0x41, 0xBE], Key::AutoGT1S);
        key_map.insert([0x42, 0xBD], Key::StandbyGT1S);
        key_map.insert([0x43, 0xBC], Key::TrackGT1S);
        key_map.insert([0x44, 0xBB], Key::DisplayGT1S);
        key_map.insert([0x45, 0xBA], Key::M1AutoGT1S);
        key_map.insert([0x46, 0xB9], Key::M10AutoGT1S);
        key_map.insert([0x47, 0xB8], Key::P1AutoGT1S);
        key_map.insert([0x48, 0xB7], Key::P10AutoGT1S);
        key_map.insert([0x63, 0x9C], Key::StandbyAutoGT1S);
        key_map.insert([0x68, 0x97], Key::P10M10AutoGT1S);
        key_map.insert([0x6E, 0x91], Key::P1M1RudderGain);
        key_map.insert([0x80, 0x7F], Key::M1Repeat);
        key_map.insert([0x81, 0x7E], Key::P1Repeat);
        key_map.insert([0x82, 0x7D], Key::M10Repeat);
        key_map.insert([0x83, 0x7C], Key::P10Repeat);
        key_map.insert([0x84, 0x7B], Key::P1M1_P10M10Released);
        key_map
    }
}
