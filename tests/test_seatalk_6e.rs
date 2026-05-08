#[cfg(test)]
mod tests_seatalk6e {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_6e::Sentence6e,
    };

    #[test]
    fn test_seatalk_parsing() {
        const TEST_DATA: [u8; 9] = [0x6E, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence6e, ParseError> = Sentence6e::parse_seatalk_data(buffer, Sentence6e::LENGTH);
        match result {
            Ok(parsed) => {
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
        const TEST_DATA: [u8; 9] = [0x6E, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence6e, ParseError> = Sentence6e::parse_seatalk_data(buffer, Sentence6e::LENGTH);
        match result {
            Ok(parsed) => {
                let generated = parsed.generate_seatalk_data();
                let mut expected = [0u8; MAX_SEATALK_LENGTH];
                expected[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);
                assert!(expected.iter().eq(generated.iter()));
            }
            _ => panic!("Unexpected error"),
        };
    }

    #[test]
    fn test_unexpected_data() {
        const TEST_DATA: [u8; 9] = [0x6E, 0x07, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence6e, ParseError> = Sentence6e::parse_seatalk_data(buffer, Sentence6e::LENGTH);
        match result {
            Err(ParseError::UnexpectedData) => {}
            _ => panic!("Expected ParseError::UnexpectedData"),
        }
    }

    #[test]
    fn test_message_length() {
        let wrong_length: usize = Sentence6e::LENGTH + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [Sentence6e::ID; MAX_SEATALK_LENGTH];
        let result: Result<Sentence6e, ParseError> = Sentence6e::parse_seatalk_data(test_buffer, wrong_length);
        match result {
            Err(ParseError::WrongLength) => {}
            _ => panic!("Expected ParseError::WrongLength"),
        }
    }

    #[test]
    fn test_message_id() {
        let wrong_id: u8 = Sentence6e::ID + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [wrong_id; MAX_SEATALK_LENGTH];
        let result: Result<Sentence6e, ParseError> = Sentence6e::parse_seatalk_data(test_buffer, Sentence6e::LENGTH);
        match result {
            Err(ParseError::WrongID) => {}
            _ => panic!("Expected ParseError::WrongID"),
        }
    }
}
