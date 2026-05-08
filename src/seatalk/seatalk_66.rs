use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Alarm {
    AngleLow = 0x08,
    AngleHigh = 0x04,
    SpeedLow = 0x02,
    SpeedHigh = 0x01,
    NoAlarm = 0x00,
}

pub struct Sentence66 {
    pub apparent_alarm: Alarm,
    pub true_alarm: Alarm,
}

/*
 66  00  XY     Wind alarm as indicated by flags in XY:
                X&8 = 8: Apparent Wind angle low
                X&4 = 4: Apparent Wind angle high
                X&2 = 2: Apparent Wind speed low
                X&1 = 1: Apparent Wind speed high
                Y&8 = 8: True Wind angle low
                Y&4 = 4: True Wind angle high
                Y&2 = 2: True Wind speed low
                Y&1 = 1: True Wind speed high (causes Wind-High-Alarm on ST40 Wind Instrument)
                XY  =00: End of wind alarm (only sent once)
*/

impl SeatalkMessage for Sentence66 {
    const ID: u8 = 0x66;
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

        let x_nibble = (buffer[2] & 0xF0) >> 4;
        let y_nibble = buffer[2] & 0x0F;

        let apparent_alarm = match x_nibble {
            0x08 => Alarm::AngleLow,
            0x04 => Alarm::AngleHigh,
            0x02 => Alarm::SpeedLow,
            0x01 => Alarm::SpeedHigh,
            0x00 => Alarm::NoAlarm,
            _ => return Err(ParseError::UnexpectedData),
        };

        let true_alarm = match y_nibble {
            0x08 => Alarm::AngleLow,
            0x04 => Alarm::AngleHigh,
            0x02 => Alarm::SpeedLow,
            0x01 => Alarm::SpeedHigh,
            0x00 => Alarm::NoAlarm,
            _ => return Err(ParseError::UnexpectedData),
        };

        Ok(Sentence66 {
            apparent_alarm,
            true_alarm,
        })
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let x_nibble = (self.apparent_alarm as u8) << 4;
        let y_nibble = self.true_alarm as u8;

        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = x_nibble | y_nibble;
        return_buffer
    }
}
