#[cfg(test)]
mod tests_seatalk6c {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_6c::{Equipment, Sentence6c},
    };

    #[test]
    fn test_seatalk_parsing() {
        const TEST_DATA: [u8; 8] = [0x6C, 0x05, 0x05, 0x70, 0x99, 0x10, 0x28, 0x2D];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence6c, ParseError> = Sentence6c::parse_seatalk_data(buffer, Sentence6c::LENGTH);
        match result {
            Ok(parsed) => {
                assert_eq!(parsed.equipment, Equipment::ST60Log);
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
        const TEST_DATA: [u8; 8] = [0x6C, 0x05, 0x05, 0x70, 0x99, 0x10, 0x28, 0x2D];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence6c, ParseError> = Sentence6c::parse_seatalk_data(buffer, Sentence6c::LENGTH);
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
        let wrong_length: usize = Sentence6c::LENGTH + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [Sentence6c::ID; MAX_SEATALK_LENGTH];
        let result: Result<Sentence6c, ParseError> = Sentence6c::parse_seatalk_data(test_buffer, wrong_length);
        match result {
            Err(ParseError::WrongLength) => {}
            _ => panic!("Expected ParseError::WrongLength"),
        }
    }

    #[test]
    fn test_message_id() {
        let wrong_id: u8 = Sentence6c::ID + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [wrong_id; MAX_SEATALK_LENGTH];
        let result: Result<Sentence6c, ParseError> = Sentence6c::parse_seatalk_data(test_buffer, Sentence6c::LENGTH);
        match result {
            Err(ParseError::WrongID) => {}
            _ => panic!("Expected ParseError::WrongID"),
        }
    }
}
