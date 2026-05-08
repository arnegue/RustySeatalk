#[cfg(test)]
mod tests_seatalk66 {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_66::Sentence66,
    };

    #[test]
    fn test_seatalk_66_parse_and_generate() {
        const TEST_DATA: [u8; 3] = [0x66, 0x00, 0x81];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence66, ParseError> = Sentence66::parse_seatalk_data(buffer, Sentence66::LENGTH);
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