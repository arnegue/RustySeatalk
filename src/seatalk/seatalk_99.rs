use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

pub struct Sentence99 {
    pub variation: i8,
}

/*
 99  00  XX       Compass variation sent by ST40 compass instrument
                  or ST1000, ST2000, ST4000+, E-80 every 10 seconds
                  but only if the variation is set on the instrument
                  Positive XX values: Variation West, Negative XX values: Variation East
                  Examples (XX => variation): 00 => 0, 01 => -1 west, 02 => -2 west ...
                                              FF => +1 east, FE => +2 east ...
                  Corresponding NMEA sentences: RMC, HDG
*/

impl SeatalkMessage for Sentence99 {
    const ID: u8 = 0x99;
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

        Ok(Sentence99 {
            variation: buffer[2] as i8,
        })
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = self.variation as u8;
        return_buffer
    }
}
