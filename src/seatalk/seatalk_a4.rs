use super::seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum DeviceID {
    Depth = 0x01,
    Speed = 0x02,
    Multi = 0x03,
    TriData = 0x04,
    TriDataRepeater = 0x05,
    Wind = 0x06,
    WMG = 0x07,
    NavdataGPS = 0x08,
    Maxview = 0x09,
    SteeringCompass = 0x0A,
    WindTrim = 0x0B,
    SpeedTrim = 0x0C,
    SeatalkGPS = 0x0D,
    SeatalkRadarST50 = 0x0E,
    RudderAngleIndicator = 0x0F,
    ST30Wind = 0x10,
    ST30BiData = 0x11,
    ST30Speed = 0x12,
    ST30Depth = 0x13,
    LCDNavCenter = 0x14,
    ApelcoLCDChartPlotter = 0x15,
    AnalogSpeedTrim = 0x16,
    AnalogDepth = 0x17,
    ST30Compass = 0x18,
    ST50NMEABridge = 0x19,
    ST80MasterView = 0xA8,
}

pub enum SentenceA4 {
    BroadCast,
    Termination,
    Answer {
        device_id: DeviceID,
        main_sw_version: u8,
        minor_sw_version: u8,
    },
}

enum A4MessageType {
    Broadcast = 0x02,
    Termination = 0x06,
    Answer = 0x12,
}

const BROADCAST_LENGTH: usize = 5;
const TERMINATION_LENGTH: usize = 7;
const DEVICE_ANSWER_LENGTH: usize = 5;

/*
Special class, which basically holds 3 other classes (depending on length and first half byte)

A4  02  00  00 00 Broadcast query to identify all devices on the bus, issued e.g. by C70 plotter
A4  06  00  00 00 00 00 Termination of request for device identification, sent e.g. by C70 plotter
A4  12  II  VV WW Device answers identification request
                    II: Unit ID (01=Depth, 02=Speed, 03=Multi, 04=Tridata, 05=Tridata repeater,
                                06=Wind, 07=WMG, 08=Navdata GPS, 09=Maxview, 0A=Steering compas,
                                0B=Wind Trim, 0C=Speed trim, 0D=Seatalk GPS, 0E=Seatalk radar ST50,
                                0F=Rudder angle indicator, 10=ST30 wind, 11=ST30 bidata, 12=ST30 speed,
                                13=ST30 depth, 14=LCD navcenter, 15=Apelco LCD chartplotter,
                                16=Analog speedtrim, 17=Analog depth, 18=ST30 compas,
                                19=ST50 NMEA bridge, A8=ST80 Masterview)
                    VV: Main Software Version
                    WW: Minor Software Version
*/
impl SeatalkMessage for SentenceA4 {
    const ID: u8 = 0xA4;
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
        } else if message_length != BROADCAST_LENGTH
            && message_length != TERMINATION_LENGTH
            && message_length != DEVICE_ANSWER_LENGTH
        {
            return Err(ParseError::WrongLength);
        }

        match buffer[1] {
            x if x == A4MessageType::Broadcast as u8 => {
                if buffer[2..BROADCAST_LENGTH] != [0u8; BROADCAST_LENGTH - 2] {
                    return Err(ParseError::UnexpectedData);
                }
                Ok(SentenceA4::BroadCast)
            }
            x if x == A4MessageType::Termination as u8 => {
                if buffer[2..TERMINATION_LENGTH] != [0u8; TERMINATION_LENGTH - 2] {
                    return Err(ParseError::UnexpectedData);
                }
                Ok(SentenceA4::Termination)
            }
            x if x == A4MessageType::Answer as u8 => {
                let device_id = match buffer[2] {
                    0x01 => DeviceID::Depth,
                    0x02 => DeviceID::Speed,
                    0x03 => DeviceID::Multi,
                    0x04 => DeviceID::TriData,
                    0x05 => DeviceID::TriDataRepeater,
                    0x06 => DeviceID::Wind,
                    0x07 => DeviceID::WMG,
                    0x08 => DeviceID::NavdataGPS,
                    0x09 => DeviceID::Maxview,
                    0x0A => DeviceID::SteeringCompass,
                    0x0B => DeviceID::WindTrim,
                    0x0C => DeviceID::SpeedTrim,
                    0x0D => DeviceID::SeatalkGPS,
                    0x0E => DeviceID::SeatalkRadarST50,
                    0x0F => DeviceID::RudderAngleIndicator,
                    0x10 => DeviceID::ST30Wind,
                    0x11 => DeviceID::ST30BiData,
                    0x12 => DeviceID::ST30Speed,
                    0x13 => DeviceID::ST30Depth,
                    0x14 => DeviceID::LCDNavCenter,
                    0x15 => DeviceID::ApelcoLCDChartPlotter,
                    0x16 => DeviceID::AnalogSpeedTrim,
                    0x17 => DeviceID::AnalogDepth,
                    0x18 => DeviceID::ST30Compass,
                    0x19 => DeviceID::ST50NMEABridge,
                    0xA8 => DeviceID::ST80MasterView,
                    _ => return Err(ParseError::UnexpectedData),
                };

                Ok(SentenceA4::Answer {
                    device_id,
                    main_sw_version: buffer[3],
                    minor_sw_version: buffer[4],
                })
            }
            _ => return Err(ParseError::UnexpectedData),
        }
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;

        match self {
            SentenceA4::BroadCast => {
                return_buffer[1] = A4MessageType::Broadcast as u8;
                return_buffer[2..BROADCAST_LENGTH].copy_from_slice(&[0u8; BROADCAST_LENGTH - 2]);
            }
            SentenceA4::Termination => {
                return_buffer[1] = A4MessageType::Termination as u8;
                return_buffer[2..TERMINATION_LENGTH]
                    .copy_from_slice(&[0u8; TERMINATION_LENGTH - 2]);
            }
            SentenceA4::Answer {
                device_id,
                main_sw_version,
                minor_sw_version,
            } => {
                return_buffer[1] = A4MessageType::Answer as u8;
                return_buffer[2] = *device_id as u8;
                return_buffer[3] = *main_sw_version;
                return_buffer[4] = *minor_sw_version;
            }
        }

        return_buffer
    }
}
