#[cfg(test)]
mod tests_seatalk24 {
    use rusty_seatalk::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_24::{Sentence24, Unit},
    };

    const TEST_DATA: [u8; 5] = [0x24, 0x02, 0x00, 0x00, 0x86];

    #[test]
    fn test_seatalk_parsing() {
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence24, ParseError> = Sentence24::parse_seatalk_data(buffer, Sentence24::LENGTH);
        match result {
            Ok(parsed) => {
                assert_eq!(parsed.unit, Unit::Kph);
            }
            _ => panic!("Unexpected error"),
        }
    }

    #[test]
    fn test_seatalk_creation() {
        let mut expected_data = [0u8; MAX_SEATALK_LENGTH];
        expected_data[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let seatalk_sentence = Sentence24 {
            unit: Unit::Kph,
        };

        let actual_data = seatalk_sentence.generate_seatalk_data();
        assert!(expected_data.iter().eq(actual_data.iter()));
    }

    #[test]
    fn test_message_length() {
        let wrong_length: usize = Sentence24::LENGTH + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [Sentence24::ID; MAX_SEATALK_LENGTH];
        let result: Result<Sentence24, ParseError> = Sentence24::parse_seatalk_data(test_buffer, wrong_length);
        match result {
            Err(ParseError::WrongLength) => {}
            _ => panic!("Expected ParseError::WrongLength"),
        }
    }

    #[test]
    fn test_message_id() {
        let wrong_id: u8 = Sentence24::ID + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [wrong_id; MAX_SEATALK_LENGTH];
        let result: Result<Sentence24, ParseError> = Sentence24::parse_seatalk_data(test_buffer, Sentence24::LENGTH);
        match result {
            Err(ParseError::WrongID) => {}
            _ => panic!("Expected ParseError::WrongID"),
        }
    }
}
