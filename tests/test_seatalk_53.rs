#[cfg(test)]
mod tests_seatalk53 {
    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    use rumamu::seatalk::{
        seatalk::{ParseError, SeatalkMessage, MAX_SEATALK_LENGTH},
        seatalk_53::Sentence53,
    };

    #[test]
    fn test_seatalk_53_parse_and_generate() {
        const TEST_DATA: [u8; 3] = [0x53, 0x20, 0x00];
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence53, ParseError> = Sentence53::parse_seatalk_data(buffer, Sentence53::LENGTH);
        match result {
            Ok(parsed) => {
                assert!(approx_eq(parsed.course_degrees, 180.0));

                let generated = parsed.generate_seatalk_data();
                let mut expected = [0u8; MAX_SEATALK_LENGTH];
                expected[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);
                assert!(expected.iter().eq(generated.iter()));
            }
            _ => panic!("Unexpected error"),
        }
    }
}