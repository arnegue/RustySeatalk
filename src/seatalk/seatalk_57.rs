use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

pub struct Sentence57 {
    pub amount_satellites: u8,
    pub horizontal_dilution: u8,
}

/*
 57  S0  DD      Sat Info: S number of sats, DD horiz. dilution of position, if S=1 -> DD=0x94
                 Corresponding NMEA sentences: GGA, GSA
*/

impl SeatalkMessage for Sentence57 {
    const ID: u8 = 0x57;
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

        Ok(Sentence57 {
            amount_satellites: buffer[1] >> 4,
            horizontal_dilution: buffer[2],
        })
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (self.amount_satellites << 4) | (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = self.horizontal_dilution;
        return_buffer
    }
}
