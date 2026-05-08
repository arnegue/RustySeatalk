use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

pub struct Sentence25 {
    pub total_miles: f64,
    pub trip_miles: f64,
}

/*
 25  Z4  XX  YY  UU  VV AW  Total & Trip Log
                  total= (XX+YY*256+Z* 4096)/ 10 [max=104857.5] nautical miles
                  trip = (UU+VV*256+W*65536)/100 [max=10485.75] nautical miles
 
 
 https://github.com/mariokonrad/marnav/blob/master/src/marnav/seatalk/message_25.cpp
 
 total= (XX+YY*256+Z*65536)/ 10 [max=104857.5] nautical miles
 (the factor for Z in the description from Thomas Knauf is wrong)
 
 (Shifting and other logical operations are faster than division and additions. Maybe some compilers would see that, but this looks way more straight forward and prettier ;-) )
*/

impl SeatalkMessage for Sentence25 {
    const ID: u8 = 0x25;
    const LENGTH: usize = 7;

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

        let total_nibble = (buffer[1] >> 4) as u32;
        let total_raw = (total_nibble << 16)
            | (buffer[3] as u32) << 8
            | (buffer[2] as u32);
        let total_miles = total_raw as f64 / 10.0;

        let trip_nibble = (buffer[6] & 0x0F) as u32;
        let trip_raw = (trip_nibble << 16)
            | (buffer[5] as u32) << 8
            | (buffer[4] as u32);
        let trip_miles = trip_raw as f64 / 100.0;

        Ok(Sentence25 {
            total_miles,
            trip_miles,
        })
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let raw_total = (self.total_miles * 10.0) as u32;
        let z = (raw_total >> 16) as u8;
        let xx = (raw_total & 0xFF) as u8;
        let yy = ((raw_total >> 8) & 0xFF) as u8;

        let raw_trip = (self.trip_miles * 100.0) as u32;
        let aw = (raw_trip >> 16) as u8;
        let uu = (raw_trip & 0xFF) as u8;
        let vv = ((raw_trip >> 8) & 0xFF) as u8;

        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (z << 4) | (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = xx;
        return_buffer[3] = yy;
        return_buffer[4] = uu;
        return_buffer[5] = vv;
        return_buffer[6] = aw;
        return_buffer
    }
}
