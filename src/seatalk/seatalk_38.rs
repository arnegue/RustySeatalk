use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

pub struct Sentence38 {
    pub x: u8,
    pub y: u8,
    pub z: u8,
}

/*
 38  X1  YY  yy  CodeLock data
*/

impl SeatalkMessage for Sentence38 {
    const ID: u8 = 0x38;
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

        Ok(Sentence38 {
            x: buffer[1] >> 4,
            y: buffer[2],
            z: buffer[3],
        })
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (self.x << 4) | (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = self.y;
        return_buffer[3] = self.z;
        return_buffer
    }
}
