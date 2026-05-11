use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

pub struct Sentence6e {}

/*
6E  07  00  00 00 00 00 00 00 00 MOB (Man Over Board), (ST80), preceded
            by a Waypoint 999 command: 82 A5 40 BF 92 6D 24 DB
I noticed on Raymarine RN300 (not sure about the byte meaning though):
6E  47  0F  E7 59 00 00 0F A7 70
*/

const AMOUNT_ZERO_BYTES: usize = 7;

impl SeatalkMessage for Sentence6e {
    const ID: u8 = 0x6E;
    const LENGTH: usize = 9;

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
        } else if buffer[2..Self::LENGTH] != [0u8; AMOUNT_ZERO_BYTES] {
            return Err(ParseError::UnexpectedData);
        }

        Ok(Sentence6e {})
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2..Self::LENGTH].copy_from_slice(&[0u8; AMOUNT_ZERO_BYTES]);
        return_buffer
    }
}
