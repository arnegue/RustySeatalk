#[cfg(test)]
mod tests_seatalk91 {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_91::Sentence91,
    };

    #[test]
    fn test_seatalk_91_parse_and_generate() {
        const TEST_DATA: [u8; 3] = [0x91, 0x00, 0x03];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence91, ParseError> = Sentence91::parse_seatalk_data(buffer, Sentence91::LENGTH);
        match result {
            Ok(parsed) => {
                assert_eq!(parsed.rudder_gain, 3);
                let generated = parsed.generate_seatalk_data();
                let mut expected = [0u8; MAX_SEATALK_LENGTH];
                expected[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);
                assert!(expected.iter().eq(generated.iter()));
            }
            _ => panic!("Unexpected error"),
        }
    }
}