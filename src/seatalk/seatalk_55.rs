pub use super::key::Key;
use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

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
        let data = [buffer[2], buffer[3]];

        match Key::from_bytes(increment_decrement, data) {
            Some(key) => Ok(Sentence55 {
                increment_decrement,
                key,
            }),
            None => Err(ParseError::UnexpectedData),
        }
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let bytes = self.key.to_bytes();

        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (self.increment_decrement << 4) | (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = bytes[0];
        return_buffer[3] = bytes[1];
        return_buffer
    }
}
