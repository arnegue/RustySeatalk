use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use bimap::BiMap;
use core::marker::Sized;
use core::result::Result;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum Unit {
    Knots,
    Mph,
    Kph,
}

pub struct Sentence24 {
    pub unit: Unit,
}

/*
 24  02  00  00  XX  Display units for Mileage & Speed
                 XX: 00=nm/knots, 06=sm/mph, 86=km/kmh
*/

impl SeatalkMessage for Sentence24 {
    const ID: u8 = 0x24;
    const LENGTH: usize = 5;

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

        let map = Self::create_unit_map();
        let incoming = [buffer[2], buffer[3], buffer[4]];

        match map.get_by_left(&incoming) {
            Some(unit) => Ok(Sentence24 { unit: *unit }),
            None => Err(ParseError::UnexpectedData),
        }
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let map = Self::create_unit_map();
        let bytes = map.get_by_right(&self.unit).unwrap();

        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2..5].copy_from_slice(bytes);
        return_buffer
    }
}

impl Sentence24 {
    fn create_unit_map() -> BiMap<[u8; 3], Unit> {
        let mut unit_map = BiMap::new();
        unit_map.insert([0x00, 0x00, 0x00], Unit::Knots);
        unit_map.insert([0x00, 0x00, 0x06], Unit::Mph);
        unit_map.insert([0x00, 0x00, 0x86], Unit::Kph);
        unit_map
    }
}
