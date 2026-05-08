#[cfg(test)]
mod tests_seatalk81 {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_81::{MessageType81, Sentence81},
    };

    #[test]
    fn test_seatalk_parsing() {
        const TEST_DATA_FINISHED: [u8; 3] = [0x81, 0x00, 0x00];
        const TEST_DATA_SETUP: [u8; 4] = [0x81, 0x01, 0x00, 0x00];

        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA_FINISHED.len()].copy_from_slice(&TEST_DATA_FINISHED);
        let result_finished: Result<Sentence81, ParseError> = Sentence81::parse_seatalk_data(buffer, TEST_DATA_FINISHED.len());
        match result_finished {
            Ok(parsed_finished) => {
                assert_eq!(parsed_finished.message_type, MessageType81::SetupFinished);
                let generated_finished = parsed_finished.generate_seatalk_data();
                let mut expected_finished = [0u8; MAX_SEATALK_LENGTH];
                expected_finished[..TEST_DATA_FINISHED.len()].copy_from_slice(&TEST_DATA_FINISHED);
                assert!(expected_finished.iter().eq(generated_finished.iter()));
            }
            _ => panic!("Unexpected error"),
        }

        buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA_SETUP.len()].copy_from_slice(&TEST_DATA_SETUP);
        let result_setup: Result<Sentence81, ParseError> = Sentence81::parse_seatalk_data(buffer, TEST_DATA_SETUP.len());
        match result_setup {
            Ok(parsed_setup) => {
                assert_eq!(parsed_setup.message_type, MessageType81::Setup);
                let generated_setup = parsed_setup.generate_seatalk_data();
                let mut expected_setup = [0u8; MAX_SEATALK_LENGTH];
                expected_setup[..TEST_DATA_SETUP.len()].copy_from_slice(&TEST_DATA_SETUP);
                assert!(expected_setup.iter().eq(generated_setup.iter()));
            }
            _ => panic!("Unexpected error"),
        }
    }

    #[test]
    fn test_seatalk_creation() {
        const TEST_DATA_FINISHED: [u8; 3] = [0x81, 0x00, 0x00];
        const TEST_DATA_SETUP: [u8; 4] = [0x81, 0x01, 0x00, 0x00];

        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA_FINISHED.len()].copy_from_slice(&TEST_DATA_FINISHED);
        let result_finished: Result<Sentence81, ParseError> = Sentence81::parse_seatalk_data(buffer, TEST_DATA_FINISHED.len());
        match result_finished {
            Ok(parsed_finished) => {
                let generated_finished = parsed_finished.generate_seatalk_data();
                let mut expected_finished = [0u8; MAX_SEATALK_LENGTH];
                expected_finished[..TEST_DATA_FINISHED.len()].copy_from_slice(&TEST_DATA_FINISHED);
                assert!(expected_finished.iter().eq(generated_finished.iter()));
            }
            _ => panic!("Unexpected error"),
        }

        buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA_SETUP.len()].copy_from_slice(&TEST_DATA_SETUP);
        let result_setup: Result<Sentence81, ParseError> = Sentence81::parse_seatalk_data(buffer, TEST_DATA_SETUP.len());
        match result_setup {
            Ok(parsed_setup) => {
                let generated_setup = parsed_setup.generate_seatalk_data();
                let mut expected_setup = [0u8; MAX_SEATALK_LENGTH];
                expected_setup[..TEST_DATA_SETUP.len()].copy_from_slice(&TEST_DATA_SETUP);
                assert!(expected_setup.iter().eq(generated_setup.iter()));
            }
            _ => panic!("Unexpected error"),
        }
    }

    #[test]
    fn test_message_length() {
        let wrong_length: usize = Sentence81::LENGTH + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [Sentence81::ID; MAX_SEATALK_LENGTH];
        let result: Result<Sentence81, ParseError> = Sentence81::parse_seatalk_data(test_buffer, wrong_length);
        match result {
            Err(ParseError::WrongLength) => {}
            _ => panic!("Expected ParseError::WrongLength"),
        }
    }

    #[test]
    fn test_message_id() {
        let wrong_id: u8 = Sentence81::ID + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [wrong_id; MAX_SEATALK_LENGTH];
        let result: Result<Sentence81, ParseError> = Sentence81::parse_seatalk_data(test_buffer, 4);
        match result {
            Err(ParseError::WrongID) => {}
            _ => panic!("Expected ParseError::WrongID"),
        }
    }
}
