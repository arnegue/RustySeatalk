use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

pub struct Sentence90 {
    pub raw_data: [u8; 1],
}

/*
Seatalk ID 0x90 raw data message
*/
impl SeatalkMessage for Sentence90 {
    const ID: u8 = 0x90;
    const LENGTH: usize = 3;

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

        let mut raw_data = [0u8; 1];
        raw_data.copy_from_slice(&buffer[2..Self::LENGTH]);

        Ok(Sentence90 { raw_data })
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2..Self::LENGTH].copy_from_slice(&self.raw_data);
        return_buffer
    }
}
