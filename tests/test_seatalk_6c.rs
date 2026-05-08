#[cfg(test)]
mod tests_seatalk6c {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_6c::{Equipment, Sentence6c},
    };

    #[test]
    fn test_seatalk_6c_parse_and_generate() {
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
}