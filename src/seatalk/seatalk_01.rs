use super::lookup::{find_bytes, find_value};
use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum Equipment {
    CourseComputer400G,
    ST60Tridata,
    ST60TridataPlus,
    ST60Log,
    ST80Masterview,
    ST80MaxiDisplay,
    SmartControllerRemoteControlHandset,
}

pub struct Sentence01 {
    pub equipment: Equipment,
}

/*
 01  05  XX XX XX XX XX XX  Equipment ID, sent at power on, reported examples:
 01  05  00 00 00 60 01 00  Course Computer 400G
 01  05  04 BA 20 28 01 00  ST60 Tridata
 01  05  70 99 10 28 01 00  ST60 Log
 01  05  F3 18 00 26 0F 06  ST80 Masterview
 01  05  FA 03 00 30 07 03  ST80 Maxi Display
 01  05  FF FF FF D0 00 00  Smart Controller Remote Control Handset
*/

const EQUIPMENT_IDS: [([u8; 6], Equipment); 7] = [
    ([0x00, 0x00, 0x00, 0x60, 0x01, 0x00], Equipment::CourseComputer400G),
    ([0x04, 0xBA, 0x20, 0x28, 0x01, 0x00], Equipment::ST60Tridata),
    ([0x87, 0x72, 0x25, 0x28, 0x01, 0x00], Equipment::ST60TridataPlus),
    ([0x70, 0x99, 0x10, 0x28, 0x01, 0x00], Equipment::ST60Log),
    ([0xF3, 0x18, 0x00, 0x26, 0x0F, 0x06], Equipment::ST80Masterview),
    ([0xFA, 0x03, 0x00, 0x30, 0x07, 0x03], Equipment::ST80MaxiDisplay),
    ([0xFF, 0xFF, 0xFF, 0xD0, 0x00, 0x00], Equipment::SmartControllerRemoteControlHandset),
];

impl SeatalkMessage for Sentence01 {
    const ID: u8 = 0x01;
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

        // Get slice
        let equipment_id: [u8; 6] = buffer[2..Self::LENGTH]
            .try_into()
            .map_err(|_| ParseError::WrongLength)?;

        // Try to extract enum
        match find_value(&EQUIPMENT_IDS, equipment_id) {
            Some(equipment) => Ok(Sentence01 { equipment }),
            None => Err(ParseError::UnexpectedData),
        }
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (Self::LENGTH - DATA_BYTES) as u8;

        return_buffer[2..Self::LENGTH].copy_from_slice(&find_bytes(&EQUIPMENT_IDS, self.equipment));
        return_buffer
    }
}
