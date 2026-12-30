use super::lookup::{find_bytes, find_value};
use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum DeviceID {
    ST600R,
    Type150150G400G,
    NMEASeatalkBridge,
}

pub struct Sentence90 {
    pub device_id: DeviceID,
}

/*
 90  00  XX    Device Identification
               XX=02  sent by ST600R ~every 2 secs
               XX=05  sent by type 150, 150G and 400G course computer
               XX=A3  sent by NMEA <-> SeaTalk bridge ~every 10 secs
*/

const DEVICE_IDS: [([u8; 1], DeviceID); 3] = [
    ([0x02], DeviceID::ST600R),
    ([0x05], DeviceID::Type150150G400G),
    ([0xA3], DeviceID::NMEASeatalkBridge),
];

impl SeatalkMessage for Sentence90 {
    const ID: u8 = 0x90;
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

        let incoming = [buffer[2]];

        match find_value(&DEVICE_IDS, incoming) {
            Some(device_id) => Ok(Sentence90 {
                device_id,
            }),
            None => Err(ParseError::UnexpectedData),
        }
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let bytes = find_bytes(&DEVICE_IDS, self.device_id);

        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = bytes[0];
        return_buffer
    }
}
