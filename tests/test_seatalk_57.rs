#[cfg(test)]
mod tests_seatalk57 {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_57::Sentence57,
    };

    #[test]
    fn test_seatalk_57_parse_and_generate() {
        const TEST_DATA: [u8; 3] = [0x57, 0x10, 0x94];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence57, ParseError> = Sentence57::parse_seatalk_data(buffer, Sentence57::LENGTH);
        match result {
            Ok(parsed) => {
                assert_eq!(parsed.amount_satellites, 1);
                assert_eq!(parsed.horizontal_dilution, 0x94);

                let generated = parsed.generate_seatalk_data();
                let mut expected = [0u8; MAX_SEATALK_LENGTH];
                expected[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);
                assert!(expected.iter().eq(generated.iter()));
            }
            _ => panic!("Unexpected error"),
        }
    }
}