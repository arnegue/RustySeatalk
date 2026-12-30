#[cfg(test)]
mod tests_seatalk58 {
    use rusty_seatalk::helper::units::DMM;
    use rusty_seatalk::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_58::{Position, Sentence58},
    };

    const TEST_DATA: [u8; 8] = [0x58, 0x25, 0x35, 0xDE, 0xA8, 0x08, 0x6E, 0x32];

    #[test]
    fn test_seatalk_parsing() {
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence58, ParseError> =
            Sentence58::parse_seatalk_data(buffer, Sentence58::LENGTH);
        match result {
            Ok(parsed) => {
                assert_eq!(parsed.position.latitude.degrees, 53);
                assert!((parsed.position.latitude.minutes - 57.0).abs() < 0.001);
                assert_eq!(parsed.position.latitude.direction, 'n');
                assert_eq!(parsed.position.longitude.degrees, 8);
                assert!((parsed.position.longitude.minutes - 28.21).abs() < 0.001);
                assert_eq!(parsed.position.longitude.direction, 'e');
            }
            _ => panic!("Unexpected error"),
        }
    }

    #[test]
    fn test_seatalk_creation() {
        let mut expected_data = [0u8; MAX_SEATALK_LENGTH];
        expected_data[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let seatalk_sentence = Sentence58 {
            position: Position {
                latitude: DMM {
                    degrees: 53,
                    minutes: 57.0,
                    direction: 'n',
                },
                longitude: DMM {
                    degrees: 8,
                    minutes: 28.21,
                    direction: 'e',
                },
            },
        };

        let actual_data = seatalk_sentence.generate_seatalk_data();
        assert!(expected_data.iter().eq(actual_data.iter()));
    }

    #[test]
    fn test_message_length() {
        let wrong_length: usize = Sentence58::LENGTH + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [Sentence58::ID; MAX_SEATALK_LENGTH];
        let result: Result<Sentence58, ParseError> =
            Sentence58::parse_seatalk_data(test_buffer, wrong_length);
        match result {
            Err(ParseError::WrongLength) => {}
            _ => panic!("Expected ParseError::WrongLength"),
        }
    }

    #[test]
    fn test_message_id() {
        let wrong_id: u8 = Sentence58::ID + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [wrong_id; MAX_SEATALK_LENGTH];
        let result: Result<Sentence58, ParseError> =
            Sentence58::parse_seatalk_data(test_buffer, Sentence58::LENGTH);
        match result {
            Err(ParseError::WrongID) => {}
            _ => panic!("Expected ParseError::WrongID"),
        }
    }
}
