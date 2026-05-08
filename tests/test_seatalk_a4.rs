#[cfg(test)]
mod tests_seatalka4 {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_a4::{DeviceID as DeviceIDA4, SentenceA4},
    };

    #[test]
    fn test_seatalk_parsing() {
        const BROADCAST: [u8; 5] = [0xA4, 0x02, 0x00, 0x00, 0x00];
        const TERMINATION: [u8; 9] = [0xA4, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        const ANSWER: [u8; 5] = [0xA4, 0x12, 0x0F, 0x34, 0x89];

        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..BROADCAST.len()].copy_from_slice(&BROADCAST);
        let result_broadcast: Result<SentenceA4, ParseError> = SentenceA4::parse_seatalk_data(buffer, BROADCAST.len());
        match result_broadcast {
            Ok(parsed_broadcast) => {
                match parsed_broadcast {
                    SentenceA4::BroadCast => {}
                    _ => panic!("Expected Broadcast variant"),
                }
                let generated_broadcast = parsed_broadcast.generate_seatalk_data();
                let mut expected_broadcast = [0u8; MAX_SEATALK_LENGTH];
                expected_broadcast[..BROADCAST.len()].copy_from_slice(&BROADCAST);
                assert!(expected_broadcast.iter().eq(generated_broadcast.iter()));
            }
            _ => panic!("Unexpected error"),
        }

        buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TERMINATION.len()].copy_from_slice(&TERMINATION);
        let result_termination: Result<SentenceA4, ParseError> = SentenceA4::parse_seatalk_data(buffer, TERMINATION.len());
        match result_termination {
            Ok(parsed_termination) => {
                match parsed_termination {
                    SentenceA4::Termination => {}
                    _ => panic!("Expected Termination variant"),
                }
                let generated_termination = parsed_termination.generate_seatalk_data();
                let mut expected_termination = [0u8; MAX_SEATALK_LENGTH];
                expected_termination[..TERMINATION.len()].copy_from_slice(&TERMINATION);
                assert!(expected_termination.iter().eq(generated_termination.iter()));
            }
            _ => panic!("Unexpected error"),
        }

        buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..ANSWER.len()].copy_from_slice(&ANSWER);
        let result_answer: Result<SentenceA4, ParseError> = SentenceA4::parse_seatalk_data(buffer, ANSWER.len());
        match result_answer {
            Ok(parsed_answer) => {
                match parsed_answer {
                    SentenceA4::Answer { device_id, main_sw_version, minor_sw_version } => {
                        assert_eq!(device_id, DeviceIDA4::RudderAngleIndicator);
                        assert_eq!(main_sw_version, 0x34);
                        assert_eq!(minor_sw_version, 0x89);
                    }
                    _ => panic!("Expected Answer variant"),
                }
                let generated_answer = parsed_answer.generate_seatalk_data();
                let mut expected_answer = [0u8; MAX_SEATALK_LENGTH];
                expected_answer[..ANSWER.len()].copy_from_slice(&ANSWER);
                assert!(expected_answer.iter().eq(generated_answer.iter()));
            }
            _ => panic!("Unexpected error"),
        }
    }

    #[test]
    fn test_seatalk_creation() {
        const BROADCAST: [u8; 5] = [0xA4, 0x02, 0x00, 0x00, 0x00];
        const TERMINATION: [u8; 9] = [0xA4, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
        const ANSWER: [u8; 5] = [0xA4, 0x12, 0x0F, 0x34, 0x89];

        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..BROADCAST.len()].copy_from_slice(&BROADCAST);
        let result_broadcast: Result<SentenceA4, ParseError> = SentenceA4::parse_seatalk_data(buffer, BROADCAST.len());
        match result_broadcast {
            Ok(parsed_broadcast) => {
                let generated_broadcast = parsed_broadcast.generate_seatalk_data();
                let mut expected_broadcast = [0u8; MAX_SEATALK_LENGTH];
                expected_broadcast[..BROADCAST.len()].copy_from_slice(&BROADCAST);
                assert!(expected_broadcast.iter().eq(generated_broadcast.iter()));
            }
            _ => panic!("Unexpected error"),
        }

        buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TERMINATION.len()].copy_from_slice(&TERMINATION);
        let result_termination: Result<SentenceA4, ParseError> = SentenceA4::parse_seatalk_data(buffer, TERMINATION.len());
        match result_termination {
            Ok(parsed_termination) => {
                let generated_termination = parsed_termination.generate_seatalk_data();
                let mut expected_termination = [0u8; MAX_SEATALK_LENGTH];
                expected_termination[..TERMINATION.len()].copy_from_slice(&TERMINATION);
                assert!(expected_termination.iter().eq(generated_termination.iter()));
            }
            _ => panic!("Unexpected error"),
        }

        buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..ANSWER.len()].copy_from_slice(&ANSWER);
        let result_answer: Result<SentenceA4, ParseError> = SentenceA4::parse_seatalk_data(buffer, ANSWER.len());
        match result_answer {
            Ok(parsed_answer) => {
                let generated_answer = parsed_answer.generate_seatalk_data();
                let mut expected_answer = [0u8; MAX_SEATALK_LENGTH];
                expected_answer[..ANSWER.len()].copy_from_slice(&ANSWER);
                assert!(expected_answer.iter().eq(generated_answer.iter()));
            }
            _ => panic!("Unexpected error"),
        }
    }

    #[test]
    fn test_message_length() {
        let wrong_length: usize = SentenceA4::LENGTH + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [SentenceA4::ID; MAX_SEATALK_LENGTH];
        let result: Result<SentenceA4, ParseError> = SentenceA4::parse_seatalk_data(test_buffer, wrong_length);
        match result {
            Err(ParseError::WrongLength) => {}
            _ => panic!("Expected ParseError::WrongLength"),
        }
    }

    #[test]
    fn test_message_id() {
        let wrong_id: u8 = SentenceA4::ID + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [wrong_id; MAX_SEATALK_LENGTH];
        let result: Result<SentenceA4, ParseError> = SentenceA4::parse_seatalk_data(test_buffer, 5);
        match result {
            Err(ParseError::WrongID) => {}
            _ => panic!("Expected ParseError::WrongID"),
        }
    }
}
