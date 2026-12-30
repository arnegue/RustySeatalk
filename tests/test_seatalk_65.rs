#[cfg(test)]
mod tests_seatalk65 {
    use rusty_seatalk::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_65::Sentence65,
    };

    const TEST_DATA: [u8; 3] = [0x65, 0x00, 0x02];

    #[test]
    fn test_seatalk_parsing() {
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence65, ParseError> = Sentence65::parse_seatalk_data(buffer, Sentence65::LENGTH);
        match result {
            Ok(_) => {
                // Parsing succeeds
                assert!(true);
            }
            _ => panic!("Unexpected error"),
        }
    }

    #[test]
    fn test_seatalk_creation() {
        let mut expected_data = [0u8; MAX_SEATALK_LENGTH];
        expected_data[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let seatalk_sentence = Sentence65 {};

        let actual_data = seatalk_sentence.generate_seatalk_data();
        assert!(expected_data.iter().eq(actual_data.iter()));
    }

    #[test]
    fn test_message_length() {
        let wrong_length: usize = Sentence65::LENGTH + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [Sentence65::ID; MAX_SEATALK_LENGTH];
        let result: Result<Sentence65, ParseError> = Sentence65::parse_seatalk_data(test_buffer, wrong_length);
        match result {
            Err(ParseError::WrongLength) => {}
            _ => panic!("Expected ParseError::WrongLength"),
        }
    }

    #[test]
    fn test_message_id() {
        let wrong_id: u8 = Sentence65::ID + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [wrong_id; MAX_SEATALK_LENGTH];
        let result: Result<Sentence65, ParseError> = Sentence65::parse_seatalk_data(test_buffer, Sentence65::LENGTH);
        match result {
            Err(ParseError::WrongID) => {}
            _ => panic!("Expected ParseError::WrongID"),
        }
    }
}
