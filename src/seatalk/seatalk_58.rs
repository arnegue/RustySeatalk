use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use crate::helper::units::DMM;
use core::marker::Sized;
use core::result::Result;

pub struct Position {
    pub latitude: DMM,
    pub longitude: DMM,
}

pub struct Sentence58 {
    pub position: Position,
}

/*
 58  Z5  LA XX YY LO QQ RR   LAT/LON
              LA Degrees LAT, LO Degrees LON
              minutes LAT = (XX*256+YY) / 1000
              minutes LON = (QQ*256+RR) / 1000
              Z&1: South (Z&1 = 0: North)
              Z&2: East  (Z&2 = 0: West)
              Raw unfiltered position, for filtered data use commands 50&51
              Corresponding NMEA sentences: RMC, GAA, GLL
*/

impl SeatalkMessage for Sentence58 {
    const ID: u8 = 0x58;
    const LENGTH: usize = 8;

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
        let lat_orientation = if first_half_byte & 1 != 0 { 's' } else { 'n' };
        let lon_orientation = if first_half_byte & 2 != 0 { 'e' } else { 'w' };

        let latitude = DMM {
            degrees: buffer[2],
            minutes: (((buffer[3] as u16) << 8) | buffer[4] as u16) as f64 / 1000.0,
            direction: lat_orientation,
        };

        let longitude = DMM {
            degrees: buffer[5],
            minutes: (((buffer[6] as u16) << 8) | buffer[7] as u16) as f64 / 1000.0,
            direction: lon_orientation,
        };

        Ok(Sentence58 {
            position: Position { latitude, longitude },
        })
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let mut first_half_byte = 0u8;
        if self.position.latitude.direction == 's' {
            first_half_byte |= 1;
        }
        if self.position.longitude.direction == 'e' {
            first_half_byte |= 2;
        }

        let la_raw_min = (self.position.latitude.minutes * 1000.0) as u16;
        let lo_raw_min = (self.position.longitude.minutes * 1000.0) as u16;

        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (first_half_byte << 4) | (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = self.position.latitude.degrees;
        return_buffer[3] = (la_raw_min >> 8) as u8;
        return_buffer[4] = (la_raw_min & 0xFF) as u8;
        return_buffer[5] = self.position.longitude.degrees;
        return_buffer[6] = (lo_raw_min >> 8) as u8;
        return_buffer[7] = (lo_raw_min & 0xFF) as u8;
        return_buffer
    }
}
