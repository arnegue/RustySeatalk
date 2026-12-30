#[cfg(test)]
mod tests_seatalk86 {
    use rusty_seatalk::seatalk::{
        seatalk::{MAX_SEATALK_LENGTH, ParseError, SeatalkMessage},
        seatalk_86::{Key, Sentence86},
    };

    const TEST_DATA: [u8; 4] = [0x86, 0x01, 0x63, 0x9C];

    #[test]
    fn test_seatalk_parsing() {
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence86, ParseError> =
            Sentence86::parse_seatalk_data(buffer, Sentence86::LENGTH);
        match result {
            Ok(parsed) => {
                assert_eq!(parsed.increment_decrement, 0);
                assert_eq!(parsed.key, Key::StandbyAutoGT1S);
            }
            _ => panic!("Unexpected error"),
        }
    }

    #[test]
    fn test_seatalk_creation() {
        let mut expected_data = [0u8; MAX_SEATALK_LENGTH];
        expected_data[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let seatalk_sentence = Sentence86 {
            increment_decrement: 0,
            key: Key::StandbyAutoGT1S,
        };

        let actual_data = seatalk_sentence.generate_seatalk_data();
        assert!(expected_data.iter().eq(actual_data.iter()));
    }

    #[test]
    fn test_message_length() {
        let wrong_length: usize = Sentence86::LENGTH + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [Sentence86::ID; MAX_SEATALK_LENGTH];
        let result: Result<Sentence86, ParseError> =
            Sentence86::parse_seatalk_data(test_buffer, wrong_length);
        match result {
            Err(ParseError::WrongLength) => {}
            _ => panic!("Expected ParseError::WrongLength"),
        }
    }

    #[test]
    fn test_message_id() {
        let wrong_id: u8 = Sentence86::ID + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [wrong_id; MAX_SEATALK_LENGTH];
        let result: Result<Sentence86, ParseError> =
            Sentence86::parse_seatalk_data(test_buffer, Sentence86::LENGTH);
        match result {
            Err(ParseError::WrongID) => {}
            _ => panic!("Expected ParseError::WrongID"),
        }
    }
}
