use super::seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum MessageType81 {
    SetupFinished = 0,
    Setup = 1,
}

pub struct Sentence81 {
    pub message_type: MessageType81,
}

/*
 81  01  00  00  Sent by course computer during setup when going past USER CAL.
 81  00  00      Sent by course computer immediately after above.
*/

impl SeatalkMessage for Sentence81 {
    const ID: u8 = 0x81;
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
        } else if message_length != 3 && message_length != Self::LENGTH {
            return Err(ParseError::WrongLength);
        }

        if buffer[2] != 0x00 {
            return Err(ParseError::UnexpectedData);
        }

        if message_length == Self::LENGTH && buffer[3] != 0x00 {
            return Err(ParseError::UnexpectedData);
        }

        let message_type = match buffer[1] {
            0 => MessageType81::SetupFinished,
            1 => MessageType81::Setup,
            _ => return Err(ParseError::UnexpectedData),
        };

        Ok(Sentence81 { message_type })
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = self.message_type as u8;
        return_buffer[2] = 0x00;
        if self.message_type == MessageType81::Setup {
            return_buffer[3] = 0x00;
        }
        return_buffer
    }
}
