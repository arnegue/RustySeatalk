use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum CounterMode {
    CountUpStart = 0,
    CountDown = 4,
    CountDownStart = 8,
}

pub struct Sentence59 {
    pub hours: u8,
    pub minutes: u8,
    pub seconds: u8,
    pub mode: CounterMode,
}

/*
 59  22  SS MM XH  Set Count Down Timer
                MM=Minutes ( 00..3B ) ( 00 .. 63 Min ), MSB:0 Count up start flag
                SS=Seconds ( 00..3B ) ( 00 .. 59 Sec )
                H=Hours    ( 0..9 )   ( 00 .. 09 Hours )
                X= Counter Mode: 0 Count up and start if MSB of MM set
                                 4 Count down
                                 8 Count down and start
                ( Example 59 22 3B 3B 49 -> Set Countdown Timer to 9.59:59 )
 59  22  0A 00 80  Sent by ST60 in countdown mode when counted down to 10 Seconds.
*/

impl SeatalkMessage for Sentence59 {
    const ID: u8 = 0x59;
    const LENGTH: usize = 5;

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

        let first_half_byte = buffer[1] >> 4;
        if first_half_byte != 0x02 {
            return Err(ParseError::UnexpectedData);
        }

        let mode = match buffer[4] >> 4 {
            0 => CounterMode::CountUpStart,
            4 => CounterMode::CountDown,
            8 => CounterMode::CountDownStart,
            _ => return Err(ParseError::UnexpectedData),
        };

        Ok(Sentence59 {
            seconds: buffer[2],
            minutes: buffer[3],
            hours: buffer[4] & 0x0F,
            mode,
        })
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (0x02 << 4) | (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = self.minutes;
        return_buffer[3] = self.seconds;
        return_buffer[4] = (self.mode as u8) << 4 | (self.hours & 0x0F);
        return_buffer
    }
}
