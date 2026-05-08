#[cfg(test)]
mod tests_seatalk21 {
    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_21::Sentence21,
    };

    #[test]
    fn test_seatalk_21_parse_and_generate() {
        const TEST_DATA: [u8; 5] = [0x21, 0x02, 0x0C, 0x5A, 0x0A];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence21, ParseError> = Sentence21::parse_seatalk_data(buffer, Sentence21::LENGTH);
        match result {
            Ok(parsed) => {
                assert!(approx_eq(parsed.mileage_miles, 6784.12));

                let generated = parsed.generate_seatalk_data();
                let mut expected = [0u8; MAX_SEATALK_LENGTH];
                expected[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);
                assert!(expected.iter().eq(generated.iter()));
            }
            _ => panic!("Unexpected error"),
        }
    }
}