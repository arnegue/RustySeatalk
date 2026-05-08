#[cfg(test)]
mod tests_seatalk58 {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_58::Sentence58,
    };

    #[test]
    fn test_seatalk_58_parse_and_generate() {
        const TEST_DATA: [u8; 8] = [0x58, 0x25, 0x35, 0xDE, 0xA8, 0x08, 0x6E, 0x32];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence58, ParseError> = Sentence58::parse_seatalk_data(buffer, Sentence58::LENGTH);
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
}