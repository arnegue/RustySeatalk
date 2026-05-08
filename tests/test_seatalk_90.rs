#[cfg(test)]
mod tests_seatalk90 {
    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_90::{DeviceID, Sentence90},
    };

    #[test]
    fn test_seatalk_90_parse_and_generate() {
        const TEST_DATA: [u8; 3] = [0x90, 0x00, 0x02];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence90, ParseError> = Sentence90::parse_seatalk_data(buffer, Sentence90::LENGTH);
        match result {
            Ok(parsed) => {
                assert_eq!(parsed.device_id, DeviceID::ST600R);
                let generated = parsed.generate_seatalk_data();
                let mut expected = [0u8; MAX_SEATALK_LENGTH];
                expected[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);
                assert!(expected.iter().eq(generated.iter()));
            }
            _ => panic!("Unexpected error"),
        }
    }
}