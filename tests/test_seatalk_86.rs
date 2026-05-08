#[cfg(test)]
mod tests_seatalk86 {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_86::Sentence86,
    };

    #[test]
    fn test_seatalk_86_parse_and_generate() {
        const TEST_DATA: [u8; 4] = [0x86, 0x01, 0x63, 0x9C];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence86, ParseError> = Sentence86::parse_seatalk_data(buffer, Sentence86::LENGTH);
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