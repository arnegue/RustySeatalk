#[cfg(test)]
mod tests_seatalk55 {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_55::Sentence55,
    };

    #[test]
    fn test_seatalk_55_parse_and_generate() {
        const TEST_DATA: [u8; 4] = [0x55, 0x11, 0x21, 0xDE];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence55, ParseError> = Sentence55::parse_seatalk_data(buffer, Sentence55::LENGTH);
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