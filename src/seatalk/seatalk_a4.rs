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
                    x if x == DeviceID::Depth as u8 => DeviceID::Depth,
                    x if x == DeviceID::Speed as u8 => DeviceID::Speed,
                    x if x == DeviceID::Multi as u8 => DeviceID::Multi,
                    x if x == DeviceID::TriData as u8 => DeviceID::TriData,
                    x if x == DeviceID::TriDataRepeater as u8 => DeviceID::TriDataRepeater,
                    x if x == DeviceID::Wind as u8 => DeviceID::Wind,
                    x if x == DeviceID::WMG as u8 => DeviceID::WMG,
                    x if x == DeviceID::NavdataGPS as u8 => DeviceID::NavdataGPS,
                    x if x == DeviceID::Maxview as u8 => DeviceID::Maxview,
                    x if x == DeviceID::SteeringCompass as u8 => DeviceID::SteeringCompass,
                    x if x == DeviceID::WindTrim as u8 => DeviceID::WindTrim,
                    x if x == DeviceID::SpeedTrim as u8 => DeviceID::SpeedTrim,
                    x if x == DeviceID::SeatalkGPS as u8 => DeviceID::SeatalkGPS,
                    x if x == DeviceID::SeatalkRadarST50 as u8 => DeviceID::SeatalkRadarST50,
                    x if x == DeviceID::RudderAngleIndicator as u8 => DeviceID::RudderAngleIndicator,
                    x if x == DeviceID::ST30Wind as u8 => DeviceID::ST30Wind,
                    x if x == DeviceID::ST30BiData as u8 => DeviceID::ST30BiData,
                    x if x == DeviceID::ST30Speed as u8 => DeviceID::ST30Speed,
                    x if x == DeviceID::ST30Depth as u8 => DeviceID::ST30Depth,
                    x if x == DeviceID::LCDNavCenter as u8 => DeviceID::LCDNavCenter,
                    x if x == DeviceID::ApelcoLCDChartPlotter as u8 => DeviceID::ApelcoLCDChartPlotter,
                    x if x == DeviceID::AnalogSpeedTrim as u8 => DeviceID::AnalogSpeedTrim,
                    x if x == DeviceID::AnalogDepth as u8 => DeviceID::AnalogDepth,
                    x if x == DeviceID::ST30Compass as u8 => DeviceID::ST30Compass,
                    x if x == DeviceID::ST50NMEABridge as u8 => DeviceID::ST50NMEABridge,
                    x if x == DeviceID::ST80MasterView as u8 => DeviceID::ST80MasterView,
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
