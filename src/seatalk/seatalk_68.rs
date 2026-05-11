use super::seatalk::{ParseError, SeatalkMessage, DATA_BYTES, MAX_SEATALK_LENGTH};
use core::marker::Sized;
use core::result::Result;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum AcknowledgementAlarms {
    ShallowWaterAlarm = 0x01,
    DeepWaterAlarm = 0x02,
    AnchorAlarm = 0x03,
    TrueWindHighAlarm = 0x04,
    TrueWindLowAlarm = 0x05,
    TrueWindAngleHigh = 0x06,
    TrueWindAngleLow = 0x07,
    ApparentWindHighAlarm = 0x08,
    ApparentWindLowAlarm = 0x09,
    ApparentWindAngleHigh = 0x0A,
    ApparentWindAngleLow = 0x0B,
}

pub struct Sentence68 {
    pub acknowledged_alarm: AcknowledgementAlarms,
}

/*
 68  X1 01 00   Alarm acknowledgment keystroke (from ST80 Masterview)
 68  X1 03 00   Alarm acknowledgment keystroke (from ST80 Masterview)   TODO 2 ST80 Masterview?
 68  41 15 00   Alarm acknowledgment keystroke (from ST40 Wind Instrument)   TODO X=4 -> ST40? maybe data[0] = 0x15 -> ST40
               X: 1=Shallow Shallow Water Alarm, 2=Deep Water Alarm, 3=Anchor Alarm
                  4=True Wind High Alarm, 5=True Wind Low Alarm, 6=True Wind Angle high
                  7=True Wind Angle low, 8=Apparent Wind high Alarm, 9=Apparent Wind low Alarm
                  A=Apparent Wind Angle high, B=Apparent Wind Angle low
*/

impl SeatalkMessage for Sentence68 {
    const ID: u8 = 0x68;
    const LENGTH: usize = 4;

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

        let ack = match buffer[1] >> 4 {
            0x01 => AcknowledgementAlarms::ShallowWaterAlarm,
            0x02 => AcknowledgementAlarms::DeepWaterAlarm,
            0x03 => AcknowledgementAlarms::AnchorAlarm,
            0x04 => AcknowledgementAlarms::TrueWindHighAlarm,
            0x05 => AcknowledgementAlarms::TrueWindLowAlarm,
            0x06 => AcknowledgementAlarms::TrueWindAngleHigh,
            0x07 => AcknowledgementAlarms::TrueWindAngleLow,
            0x08 => AcknowledgementAlarms::ApparentWindHighAlarm,
            0x09 => AcknowledgementAlarms::ApparentWindLowAlarm,
            0x0A => AcknowledgementAlarms::ApparentWindAngleHigh,
            0x0B => AcknowledgementAlarms::ApparentWindAngleLow,
            _ => return Err(ParseError::UnexpectedData),
        };

        if buffer[2] != 0x01 || buffer[3] != 0x00 {
            return Err(ParseError::UnexpectedData);
        }

        Ok(Sentence68 {
            acknowledged_alarm: ack,
        })
    }

    fn generate_seatalk_data(&self) -> [u8; MAX_SEATALK_LENGTH] {
        let first_half_byte_byte = (self.acknowledged_alarm as u8) << 4;
        let mut return_buffer = [0u8; MAX_SEATALK_LENGTH];
        return_buffer[0] = Self::ID;
        return_buffer[1] = first_half_byte_byte | (Self::LENGTH - DATA_BYTES) as u8;
        return_buffer[2] = 0x01;
        return_buffer[3] = 0x00;
        return_buffer
    }
}
