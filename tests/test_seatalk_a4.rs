#[cfg(test)]
mod tests_seatalka4 {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_a4::{DeviceID, SentenceA4},
    };

    #[test]
    fn test_seatalk_parsing_broadcast() {
        // Test normal parsing
        let mut test_buffer = [0u8; MAX_SEATALK_LENGTH];
        let data = [0xA4, 0x02, 0x00, 0x00, 0x00];
        test_buffer[..data.len()].copy_from_slice(&data);

        let result: Result<SentenceA4, ParseError> =
            SentenceA4::parse_seatalk_data(test_buffer, SentenceA4::LENGTH);
        match result {
            Ok(sentencea4) => match sentencea4 {
                SentenceA4::BroadCast => {}
                _ => panic!("Expected Broadcast variant"),
            },
            _ => panic!("Unexpected error"),
        }
    }

    #[test]
    fn test_seatalk_parsing_termination() {
        // Test normal parsing
        let mut test_buffer = [0u8; MAX_SEATALK_LENGTH];
        let data = [0xA4, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        test_buffer[..data.len()].copy_from_slice(&data);

        let result: Result<SentenceA4, ParseError> =
            SentenceA4::parse_seatalk_data(test_buffer, SentenceA4::LENGTH);
        match result {
            Ok(sentencea4) => match sentencea4 {
                SentenceA4::Termination => {}
                _ => panic!("Expected Termination variant"),
            },
            _ => panic!("Unexpected error"),
        }
    }

    #[test]
    fn test_seatalk_parsing_answer() {
        // Test normal parsing
        let mut test_buffer = [0u8; MAX_SEATALK_LENGTH];
        let data = [0xA4, 0x12, 0x0F, 0x34, 0x89];
        test_buffer[..data.len()].copy_from_slice(&data);

        let result: Result<SentenceA4, ParseError> =
            SentenceA4::parse_seatalk_data(test_buffer, SentenceA4::LENGTH);
        match result {
            Ok(sentencea4) => match sentencea4 {
                SentenceA4::Answer { device_id, main_sw_version, minor_sw_version } => {
                    assert_eq!(device_id, DeviceID::RudderAngleIndicator);
                    assert_eq!(main_sw_version, 0x34);
                    assert_eq!(minor_sw_version, 0x89);
                }
                _ => panic!("Expected Answer variant"),
            },
            _ => panic!("Unexpected error"),
        }
    }

    #[test]
    fn test_seatalk_creation_broadcast() {
        let mut expected_data = [0u8; MAX_SEATALK_LENGTH];
        let data = [0xA4, 0x02, 0x00, 0x00, 0x00];
        expected_data[..data.len()].copy_from_slice(&data);

        let seatalk_sentence = SentenceA4::BroadCast {};

        let actual_data = seatalk_sentence.generate_seatalk_data();
        assert!(expected_data.iter().eq(actual_data.iter()));
    }

    #[test]
    fn test_seatalk_creation_termination() {
        let mut expected_data = [0u8; MAX_SEATALK_LENGTH];
        let data = [0xA4, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        expected_data[..data.len()].copy_from_slice(&data);

        let seatalk_sentence = SentenceA4::Termination {};

        let actual_data = seatalk_sentence.generate_seatalk_data();
        assert!(expected_data.iter().eq(actual_data.iter()));
    }

    #[test]
    fn test_seatalk_creation_answer() {
        let mut expected_data = [0u8; MAX_SEATALK_LENGTH];
        let data = [0xA4, 0x12, 0x0F, 0x34, 0x89];
        expected_data[..data.len()].copy_from_slice(&data);

        let seatalk_sentence = SentenceA4::Answer {
            device_id: DeviceID::RudderAngleIndicator,
            main_sw_version: 0x34,
            minor_sw_version: 0x89,
        };

        let actual_data = seatalk_sentence.generate_seatalk_data();
        assert!(expected_data.iter().eq(actual_data.iter()));
    }

    #[test]
    fn test_message_length() {
        // Tests parsing a message with a wrong length
        let wrong_length: usize = SentenceA4::LENGTH + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [SentenceA4::ID; MAX_SEATALK_LENGTH];
        let result: Result<SentenceA4, ParseError> =
            SentenceA4::parse_seatalk_data(test_buffer, wrong_length);
        match result {
            Err(ParseError::WrongLength) => {} // Match the specific error variant
            _ => panic!("Expected ParseError::WrongLength"),
        }
    }

    #[test]
    fn test_message_id() {
        // Tests parsing a message with a wrong message ID
        let wrong_id: u8 = SentenceA4::ID + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [wrong_id; MAX_SEATALK_LENGTH];
        let result: Result<SentenceA4, ParseError> = SentenceA4::parse_seatalk_data(test_buffer, 5);
        match result {
            Err(ParseError::WrongID) => {} // Match the specific error variant
            _ => panic!("Expected ParseError::WrongID"),
        }
    }
}
