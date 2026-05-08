use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Deadband {
    Automatic = 1,
    Minimum = 2,
}

pub struct Sentence87 {
    pub response_level: Deadband,
}

/*
 87  00  0X        Set Response level
               X=1  Response level 1: Automatic Deadband
               X=2  Response level 2: Minimum Deadband
*/

impl SeatalkMessage for Sentence87 {
    const ID: u8 = 0x87;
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

        let response_level = match buffer[2] {
            1 => Deadband::Automatic,
            2 => Deadband::Minimum,
            _ => return Err(ParseError::UnexpectedData),
        };

        Ok(Sentence87 { response_level })
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = self.response_level as u8;
        return_buffer
    }
}
