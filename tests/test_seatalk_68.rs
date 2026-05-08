#[cfg(test)]
mod tests_seatalk68 {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_68::{AcknowledgementAlarms, Sentence68},
    };

    #[test]
    fn test_seatalk_68_parse_and_generate() {
        const TEST_DATA: [u8; 4] = [0x68, 0x21, 0x01, 0x00];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence68, ParseError> = Sentence68::parse_seatalk_data(buffer, Sentence68::LENGTH);
        match result {
            Ok(parsed) => {
                assert_eq!(parsed.acknowledged_alarm, AcknowledgementAlarms::DeepWaterAlarm);
                let generated = parsed.generate_seatalk_data();
                let mut expected = [0u8; MAX_SEATALK_LENGTH];
                expected[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);
                assert!(expected.iter().eq(generated.iter()));
            }
            _ => panic!("Unexpected error"),
        }
    }
}