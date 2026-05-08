use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

pub struct Sentence82 {
    pub name: String,
}

/*
 82  05  XX  xx YY yy ZZ zz   Target waypoint name
              XX+xx = YY+yy = ZZ+zz = FF (allows error detection)
              Takes the last 4 chars of name, assumes upper case only
              Char= ASCII-Char - 0x30
              XX&0x3F: char1
              (YY&0xF)*4+(XX&0xC0)/64: char2
              (ZZ&0x3)*16+(YY&0xF0)/16: char3
              (ZZ&0xFC)/4: char4
              Corresponding NMEA sentences: RMB, APB, BWR, BWC
*/

impl SeatalkMessage for Sentence82 {
    const ID: u8 = 0x82;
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

        let x = buffer[2];
        let x_low = buffer[3];
        let y = buffer[4];
        let y_low = buffer[5];
        let z = buffer[6];
        let z_low = buffer[7];

        if x.wrapping_add(x_low) == y.wrapping_add(y_low)
            && y.wrapping_add(y_low) == z.wrapping_add(z_low)
            && x.wrapping_add(x_low) != 0xFF
        {
            return Err(ParseError::UnexpectedData);
        }

        let char1 = 0x30 + (x & 0x3F);
        let char2 = 0x30 + (((y & 0x0F) << 2) | ((x & 0xC0) >> 6));
        let char3 = 0x30 + (((z & 0x03) << 4) | ((y & 0xF0) >> 4));
        let char4 = 0x30 + ((z & 0xFC) >> 2);

        let name = String::from_utf8(vec![char1, char2, char3, char4])
            .map_err(|_| ParseError::UnexpectedData)?;

        Ok(Sentence82 { name })
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let bytes = self.name.as_bytes();
        assert!(bytes.len() == 4, "Waypoint name must be exactly 4 ASCII characters");

        let char_1 = bytes[0] - 0x30;
        let char_2 = bytes[1] - 0x30;
        let char_3 = bytes[2] - 0x30;
        let char_4 = bytes[3] - 0x30;

        let x_byte = (char_1 & 0x3F) | ((char_2 & 0x03) << 6);
        let x_byte_low = 0xFFu8.wrapping_sub(x_byte);
        let y_byte = (char_2 >> 2) | ((char_3 & 0x0F) << 4);
        let y_byte_low = 0xFFu8.wrapping_sub(y_byte);
        let z_byte = ((char_3 & 0x03) << 4) | (char_4 << 2);
        let z_byte_low = 0xFFu8.wrapping_sub(z_byte);

        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = x_byte;
        return_buffer[3] = x_byte_low;
        return_buffer[4] = y_byte;
        return_buffer[5] = y_byte_low;
        return_buffer[6] = z_byte;
        return_buffer[7] = z_byte_low;
        return_buffer
    }
}
