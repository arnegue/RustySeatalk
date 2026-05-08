#[cfg(test)]
mod tests_seatalk59 {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_59::{CounterMode, Sentence59},
    };

    #[test]
    fn test_seatalk_parsing() {
        const TEST_DATA: [u8; 5] = [0x59, 0x22, 0x3B, 0x3B, 0x49];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence59, ParseError> = Sentence59::parse_seatalk_data(buffer, Sentence59::LENGTH);
        match result {
            Ok(parsed) => {
                assert_eq!(parsed.hours, 9);
                assert_eq!(parsed.minutes, 0x3B);
                assert_eq!(parsed.seconds, 0x3B);
                assert_eq!(parsed.mode, CounterMode::CountDown);

                let generated = parsed.generate_seatalk_data();
                let mut expected = [0u8; MAX_SEATALK_LENGTH];
                expected[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);
                assert!(expected.iter().eq(generated.iter()));
            }
            _ => panic!("Unexpected error"),
        }
    }

    #[test]
    fn test_seatalk_creation() {
        const TEST_DATA: [u8; 5] = [0x59, 0x22, 0x3B, 0x3B, 0x49];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence59, ParseError> = Sentence59::parse_seatalk_data(buffer, Sentence59::LENGTH);
        match result {
            Ok(parsed) => {
        let generated = parsed.generate_seatalk_data();
        let mut expected = [0u8; MAX_SEATALK_LENGTH];
        expected[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);
        assert!(expected.iter().eq(generated.iter()));            }
            _ => panic!("Unexpected error"),
        };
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
