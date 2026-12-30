#[cfg(test)]
mod tests_seatalk59 {
    use rusty_seatalk::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_59::{CounterMode, Sentence59},
    };

    const TEST_DATA: [u8; 5] = [0x59, 0x22, 0x3B, 0x3B, 0x49];

    #[test]
    fn test_seatalk_parsing() {
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence59, ParseError> = Sentence59::parse_seatalk_data(buffer, Sentence59::LENGTH);
        match result {
            Ok(parsed) => {
                assert_eq!(parsed.hours, 9);
                assert_eq!(parsed.minutes, 0x3B);
                assert_eq!(parsed.seconds, 0x3B);
                assert_eq!(parsed.mode, CounterMode::CountDown);
            }
            _ => panic!("Unexpected error"),
        }
    }

    #[test]
    fn test_seatalk_creation() {
        let mut expected_data = [0u8; MAX_SEATALK_LENGTH];
        expected_data[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let seatalk_sentence = Sentence59 {
            hours: 9,
            minutes: 0x3B,
            seconds: 0x3B,
            mode: CounterMode::CountDown,
        };

        let actual_data = seatalk_sentence.generate_seatalk_data();
        assert!(expected_data.iter().eq(actual_data.iter()));
    }

    #[test]
    fn test_message_length() {
        let wrong_length: usize = Sentence59::LENGTH + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [Sentence59::ID; MAX_SEATALK_LENGTH];
        let result: Result<Sentence59, ParseError> = Sentence59::parse_seatalk_data(test_buffer, wrong_length);
        match result {
            Err(ParseError::WrongLength) => {}
            _ => panic!("Expected ParseError::WrongLength"),
        }
    }

    #[test]
    fn test_message_id() {
        let wrong_id: u8 = Sentence59::ID + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [wrong_id; MAX_SEATALK_LENGTH];
        let result: Result<Sentence59, ParseError> = Sentence59::parse_seatalk_data(test_buffer, Sentence59::LENGTH);
        match result {
            Err(ParseError::WrongID) => {}
            _ => panic!("Expected ParseError::WrongID"),
        }
    }
}
