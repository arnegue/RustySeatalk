#[cfg(test)]
mod tests_seatalk99 {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_99::Sentence99,
    };

    #[test]
    fn test_seatalk_99_parse_and_generate() {
        const TEST_DATA: [u8; 3] = [0x99, 0x00, 0xE4];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence99, ParseError> = Sentence99::parse_seatalk_data(buffer, Sentence99::LENGTH);
        match result {
            Ok(parsed) => {
                assert_eq!(parsed.variation, -28);
                let generated = parsed.generate_seatalk_data();
                let mut expected = [0u8; MAX_SEATALK_LENGTH];
                expected[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);
                assert!(expected.iter().eq(generated.iter()));
            }
            _ => panic!("Unexpected error"),
        }
    }
}