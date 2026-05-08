use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

pub struct Sentence22 {
    pub mileage_miles: f64,
}

/*
 22  02  XX  XX  00  Total Mileage: XXXX/10 nautical miles
*/

impl SeatalkMessage for Sentence22 {
    const ID: u8 = 0x22;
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

        let raw_value = (buffer[3] as u16) << 8 | buffer[2] as u16;

        Ok(Sentence22 {
            mileage_miles: raw_value as f64 / 10.0,
        })
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let raw_total = (self.mileage_miles * 10.0) as u16;
        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = raw_total as u8;
        return_buffer[3] = (raw_total >> 8) as u8;
        return_buffer[4] = 0x00;
        return_buffer
    }
}
