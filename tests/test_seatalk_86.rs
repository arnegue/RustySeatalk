#[cfg(test)]
mod tests_seatalk86 {
    use rusty_seatalk::seatalk::{
        seatalk::{MAX_SEATALK_LENGTH, ParseError, SeatalkMessage},
        seatalk_86::{Key, Sentence86},
    };

    const TEST_DATA: [u8; 4] = [0x86, 0x01, 0x63, 0x9C];

    #[test]
    fn test_seatalk_parsing() {
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let result: Result<Sentence86, ParseError> =
            Sentence86::parse_seatalk_data(buffer, Sentence86::LENGTH);
        match result {
            Ok(parsed) => {
                assert_eq!(parsed.increment_decrement, 0);
                assert_eq!(parsed.key, Key::StandbyAutoGT1S);
            }
            _ => panic!("Unexpected error"),
        }
    }

    #[test]
    fn test_seatalk_creation() {
        let mut expected_data = [0u8; MAX_SEATALK_LENGTH];
        expected_data[..TEST_DATA.len()].copy_from_slice(&TEST_DATA);

        let seatalk_sentence = Sentence86 {
            increment_decrement: 0,
            key: Key::StandbyAutoGT1S,
        };

        let actual_data = seatalk_sentence.generate_seatalk_data();
        assert!(expected_data.iter().eq(actual_data.iter()));
    }

    #[test]
    fn test_message_length() {
        let wrong_length: usize = Sentence86::LENGTH + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [Sentence86::ID; MAX_SEATALK_LENGTH];
        let result: Result<Sentence86, ParseError> =
            Sentence86::parse_seatalk_data(test_buffer, wrong_length);
        match result {
            Err(ParseError::WrongLength) => {}
            _ => panic!("Expected ParseError::WrongLength"),
        }
    }

    #[test]
    fn test_message_id() {
        let wrong_id: u8 = Sentence86::ID + 1;
        let test_buffer: [u8; MAX_SEATALK_LENGTH] = [wrong_id; MAX_SEATALK_LENGTH];
        let result: Result<Sentence86, ParseError> =
            Sentence86::parse_seatalk_data(test_buffer, Sentence86::LENGTH);
        match result {
            Err(ParseError::WrongID) => {}
            _ => panic!("Expected ParseError::WrongID"),
        }
    }

    fn assert_round_trip(sender: u8, bytes: [u8; 2], key: Key) {
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..4].copy_from_slice(&[0x86, (sender << 4) | 0x01, bytes[0], bytes[1]]);

        match Sentence86::parse_seatalk_data(buffer, Sentence86::LENGTH) {
            Ok(parsed) => {
                assert_eq!(parsed.increment_decrement, sender);
                assert_eq!(parsed.key, key);
                assert_eq!(parsed.generate_seatalk_data(), buffer);
            }
            _ => panic!("Could not parse {key:?}"),
        }
    }

    #[test]
    fn test_remote_control_keys() {
        for (bytes, key) in [
            ([0x05, 0xFA], Key::M1),
            ([0x06, 0xF9], Key::M10),
            ([0x07, 0xF8], Key::P1),
            ([0x08, 0xF7], Key::P10),
            ([0x20, 0xDF], Key::P1M1),
            ([0x21, 0xDE], Key::M1M10),
            ([0x22, 0xDD], Key::P1P10),
            ([0x28, 0xD7], Key::P10M10),
            ([0x45, 0xBA], Key::M1GT1S),
            ([0x46, 0xB9], Key::M10GT1S),
            ([0x47, 0xB8], Key::P1GT1S),
            ([0x48, 0xB7], Key::P10GT1S),
            ([0x60, 0xDF], Key::P1M1GT1S),
            ([0x61, 0x9E], Key::M1M10GT1S),
            ([0x62, 0x9D], Key::P1P10GT1S),
            ([0x64, 0x9B], Key::P10M10GT1S),
        ] {
            assert_round_trip(1, bytes, key);
        }
    }

    #[test]
    fn test_autopilot_keys() {
        for (bytes, key) in [
            ([0x01, 0xFE], Key::Auto),
            ([0x02, 0xFD], Key::Standby),
            ([0x03, 0xFC], Key::Track),
            ([0x04, 0xFB], Key::Display),
            ([0x05, 0xFA], Key::M1Auto),
            ([0x06, 0xF9], Key::M10Auto),
            ([0x07, 0xF8], Key::P1Auto),
            ([0x08, 0xF7], Key::P10Auto),
            ([0x09, 0xF6], Key::M1Resp),
            ([0x0A, 0xF5], Key::P1Resp),
            ([0x21, 0xDE], Key::M1M10PortTack),
            ([0x22, 0xDD], Key::P1P10StbTack),
            ([0x23, 0xDC], Key::StandbyAuto),
            ([0x28, 0xD7], Key::P10M10Auto),
            ([0x2E, 0xD1], Key::P1M1Resp),
            ([0x41, 0xBE], Key::AutoGT1S),
            ([0x42, 0xBD], Key::StandbyGT1S),
            ([0x43, 0xBC], Key::TrackGT1S),
            ([0x44, 0xBB], Key::DisplayGT1S),
            ([0x45, 0xBA], Key::M1AutoGT1S),
            ([0x46, 0xB9], Key::M10AutoGT1S),
            ([0x47, 0xB8], Key::P1AutoGT1S),
            ([0x48, 0xB7], Key::P10AutoGT1S),
            ([0x63, 0x9C], Key::StandbyAutoGT1S),
            ([0x68, 0x97], Key::P10M10AutoGT1S),
            ([0x6E, 0x91], Key::P1M1RudderGain),
            ([0x80, 0x7F], Key::M1Repeat),
            ([0x81, 0x7E], Key::P1Repeat),
            ([0x82, 0x7D], Key::M10Repeat),
            ([0x83, 0x7C], Key::P10Repeat),
            ([0x84, 0x7B], Key::P1M1P10M10Released),
        ] {
            assert_round_trip(0, bytes, key);
            assert_round_trip(2, bytes, key);
        }
    }

    #[test]
    fn test_unique_codes_from_any_sender() {
        assert_round_trip(1, [0x01, 0xFE], Key::Auto);
        assert_round_trip(0, [0x20, 0xDF], Key::P1M1);
    }

    #[test]
    fn test_unexpected_data() {
        let mut buffer = [0u8; MAX_SEATALK_LENGTH];
        buffer[..4].copy_from_slice(&[0x86, 0x11, 0xFF, 0xFF]);
        match Sentence86::parse_seatalk_data(buffer, Sentence86::LENGTH) {
            Err(ParseError::UnexpectedData) => {}
            _ => panic!("Expected ParseError::UnexpectedData"),
        }
    }
}
