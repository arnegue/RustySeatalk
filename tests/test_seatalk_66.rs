#[cfg(test)]
mod tests_seatalk66 {
    use rusty_seatalk::seatalk::{
        seatalk::{MAX_SEATALK_LENGTH, ParseError, SeatalkMessage},
        seatalk_66::{Alarm, Sentence66},
    };

    const TEST_DATA: [u8; 3] = [0x66, 0x00, 0x81];

    #[test]
    fn test_seatalk_parsing() {
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence66, ParseError> =
            Sentence66::parse_seatalk_data(buffer, Sentence66::LENGTH);
        match result {
            Ok(parsed) => {
                assert_eq!(parsed.apparent_alarm, Alarm::AngleLow);
                assert_eq!(parsed.true_alarm, Alarm::SpeedHigh);
            }
            _ => panic!("Unexpected error"),
        }
    }

    #[test]
    fn test_seatalk_creation() {
        let mut expected_data = [0u8; MAX_SEATALK_LENGTH];
        expected_data[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let seatalk_sentence = Sentence66 {
            apparent_alarm: Alarm::AngleLow,
            true_alarm: Alarm::SpeedHigh,
        };

        let actual_data = seatalk_sentence.generate_seatalk_data();
        assert!(expected_data.iter().eq(actual_data.iter()));
    }

    #[test]
    fn test_message_length() {
        let wrong_length: usize = Sentence66::LENGTH + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [Sentence66::ID; MAX_SEATALK_LENGTH];
        let result: Result<Sentence66, ParseError> =
            Sentence66::parse_seatalk_data(test_buffer, wrong_length);
        match result {
            Err(ParseError::WrongLength) => {}
            _ => panic!("Expected ParseError::WrongLength"),
        }
    }

    #[test]
    fn test_message_id() {
        let wrong_id: u8 = Sentence66::ID + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [wrong_id; MAX_SEATALK_LENGTH];
        let result: Result<Sentence66, ParseError> =
            Sentence66::parse_seatalk_data(test_buffer, Sentence66::LENGTH);
        match result {
            Err(ParseError::WrongID) => {}
            _ => panic!("Expected ParseError::WrongID"),
        }
    }
}
