use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

pub struct Sentence55 {
    pub raw_data: [u8; 2],
}

/*
Seatalk ID 0x55 raw data message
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

        let mut raw_data = [0u8; 2];
        raw_data.copy_from_slice(&buffer[2..Self::LENGTH]);

        Ok(Sentence55 { raw_data })
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2..Self::LENGTH].copy_from_slice(&self.raw_data);
        return_buffer
    }
}
