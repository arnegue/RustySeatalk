#[cfg(test)]
mod tests_seatalk87 {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_87::{Deadband, Sentence87},
    };

    #[test]
    fn test_seatalk_87_parse_and_generate() {
        const TEST_DATA: [u8; 3] = [0x87, 0x00, 0x02];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence87, ParseError> = Sentence87::parse_seatalk_data(buffer, Sentence87::LENGTH);
        match result {
            Ok(parsed) => {
                assert_eq!(parsed.response_level, Deadband::Minimum);
                let generated = parsed.generate_seatalk_data();
                let mut expected = [0u8; MAX_SEATALK_LENGTH];
                expected[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);
                assert!(expected.iter().eq(generated.iter()));
            }
            _ => panic!("Unexpected error"),
        }
    }
}