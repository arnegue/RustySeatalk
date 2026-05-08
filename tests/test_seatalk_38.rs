#[cfg(test)]
mod tests_seatalk38 {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_38::Sentence38,
    };

    #[test]
    fn test_seatalk_parsing() {
        const TEST_DATA: [u8; 4] = [0x38, 0xF1, 0xF8, 0x01];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence38, ParseError> = Sentence38::parse_seatalk_data(buffer, Sentence38::LENGTH);
        match result {
            Ok(parsed) => {
                assert_eq!(parsed.x, 15);
                assert_eq!(parsed.y, 0xF8);
                assert_eq!(parsed.z, 1);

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
        const TEST_DATA: [u8; 4] = [0x38, 0xF1, 0xF8, 0x01];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence38, ParseError> = Sentence38::parse_seatalk_data(buffer, Sentence38::LENGTH);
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
        let wrong_length: usize = Sentence38::LENGTH + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [Sentence38::ID; MAX_SEATALK_LENGTH];
        let result: Result<Sentence38, ParseError> = Sentence38::parse_seatalk_data(test_buffer, wrong_length);
        match result {
            Err(ParseError::WrongLength) => {}
            _ => panic!("Expected ParseError::WrongLength"),
        }
    }

    #[test]
    fn test_message_id() {
        let wrong_id: u8 = Sentence38::ID + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [wrong_id; MAX_SEATALK_LENGTH];
        let result: Result<Sentence38, ParseError> = Sentence38::parse_seatalk_data(test_buffer, Sentence38::LENGTH);
        match result {
            Err(ParseError::WrongID) => {}
            _ => panic!("Expected ParseError::WrongID"),
        }
    }
}
