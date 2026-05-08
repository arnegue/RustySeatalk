#[cfg(test)]
mod tests_seatalk24 {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_24::{Sentence24, Unit},
    };

    #[test]
    fn test_seatalk_24_parse_and_generate() {
        const TEST_DATA: [u8; 5] = [0x24, 0x02, 0x00, 0x00, 0x86];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence24, ParseError> = Sentence24::parse_seatalk_data(buffer, Sentence24::LENGTH);
        match result {
            Ok(parsed) => {
                assert_eq!(parsed.unit, Unit::Kph);

                let generated = parsed.generate_seatalk_data();
                let mut expected = [0u8; MAX_SEATALK_LENGTH];
                expected[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);
                assert!(expected.iter().eq(generated.iter()));
            }
            _ => panic!("Unexpected error"),
        }
    }
}