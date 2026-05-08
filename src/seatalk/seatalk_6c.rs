use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use bimap::BiMap;
use core::marker::Sized;
use core::result::Result;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum Equipment {
    ST60Tridata,
    ST60TridataPlus,
    ST60Log,
    ST80Masterview,
}

pub struct Sentence6c {
    pub equipment: Equipment,
}

/*
 6C  05  XX XX XX XX XX XX Second equipment-ID datagram (follows 01...), reported examples:
         04 BA 20 28 2D 2D ST60 Tridata
         05 70 99 10 28 2D ST60 Log
         F3 18 00 26 2D 2D ST80 Masterview
*/

impl SeatalkMessage for Sentence6c {
    const ID: u8 = 0x6C;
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

        let map = Self::create_equipment_map();
        let equipment_id = [
            buffer[2],
            buffer[3],
            buffer[4],
            buffer[5],
            buffer[6],
            buffer[7],
        ];

        match map.get_by_left(&equipment_id) {
            Some(equipment) => Ok(Sentence6c {
                equipment: *equipment,
            }),
            None => Err(ParseError::UnexpectedData),
        }
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let map = Self::create_equipment_map();
        let bytes = map.get_by_right(&self.equipment).unwrap();

        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2..8].copy_from_slice(bytes);
        return_buffer
    }
}

impl Sentence6c {
    fn create_equipment_map() -> BiMap<[u8; 6], Equipment> {
        let mut equipment_map = BiMap::new();
        equipment_map.insert([0x04, 0xBA, 0x20, 0x28, 0x2D, 0x2D], Equipment::ST60Tridata);
        equipment_map.insert([0x87, 0x72, 0x25, 0x28, 0x2D, 0x2D], Equipment::ST60TridataPlus);
        equipment_map.insert([0x05, 0x70, 0x99, 0x10, 0x28, 0x2D], Equipment::ST60Log);
        equipment_map.insert([0xF3, 0x18, 0x00, 0x26, 0x2D, 0x2D], Equipment::ST80Masterview);
        equipment_map
    }
}
