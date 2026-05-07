use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

pub struct Sentence53 {
    pub course_degrees: f64,
}

/*
53  U0  VW      Course over Ground (COG) in degrees
*/
impl SeatalkMessage for Sentence53 {
    const ID: u8 = 0x53;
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

        let first_half = buffer[1] >> 4;
        let val1 = (first_half & 0b0011) as f64 * 90.0;
        let val2 = ((buffer[2] & 0b00111111) as f64) / 8.0;
        let val3 = (first_half & 0b1100) as f64;

        Ok(Sentence53 {
            course_degrees: val1 + val2 + val3,
        })
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let u_0 = ((self.course_degrees / 90.0) as u8) & 0b0011;
        let u_1 = (((self.course_degrees % 2.0) * 8.0) as u8) & 0b1100;
        let data_0 = (((self.course_degrees % 90.0) / 2.0) as u8) & 0b00111111;

        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = ((u_0 | u_1) << 4) | (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = data_0;
        return_buffer
    }
}
