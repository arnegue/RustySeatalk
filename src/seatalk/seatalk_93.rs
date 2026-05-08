use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

pub struct Sentence93 {}

/*
 93  00  00      Enter AP-Setup: Sent by course computer before
                 finally entering the dealer setup. It is repeated
                 once per second, and times out after ten seconds.
                 While this is being sent, command 86 X1 68 97 is
                 needed for final entry into Setup. (600R generates
                 this when –1 & +1 are pressed simultaneously in this
                 mode).
*/

impl SeatalkMessage for Sentence93 {
    const ID: u8 = 0x93;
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
        } else if buffer[2] != 0x00 {
            return Err(ParseError::UnexpectedData);
        }

        Ok(Sentence93 {})
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = 0x00;
        return_buffer
    }
}
