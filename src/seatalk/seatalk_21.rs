use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

pub struct Sentence21 {
    pub mileage_miles: f64,
}

/*
 21  02  XX  XX  0X  Trip Mileage: XXXXX/100 nautical miles
*/

impl SeatalkMessage for Sentence21 {
    const ID: u8 = 0x21;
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

        let raw_value = ((buffer[4] as u32 & 0x0F) << 16)
            | ((buffer[3] as u32) << 8)
            | (buffer[2] as u32);

        Ok(Sentence21 {
            mileage_miles: raw_value as f64 / 100.0,
        })
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let raw_total = (self.mileage_miles * 100.0) as u32;
        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = raw_total as u8;
        return_buffer[3] = (raw_total >> 8) as u8;
        return_buffer[4] = ((raw_total >> 16) & 0x0F) as u8;
        return_buffer
    }
}
