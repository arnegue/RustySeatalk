use super::lookup::{find_bytes, find_value};

const SENDER_REMOTE_CONTROL: u8 = 1; // Z101 remote control. Every other sender is an autopilot

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum Key {
    M1,
    M10,
    P1,
    P10,
    P1M1,
    M1M10,
    P1P10,
    P10M10,
    M1GT1S,
    M10GT1S,
    P1GT1S,
    P10GT1S,
    P1M1GT1S,
    M1M10GT1S,
    P1P10GT1S,
    P10M10GT1S,
    Auto,
    Standby,
    Track,
    Display,
    StandbyAuto,
    AutoGT1S,
    StandbyGT1S,
    TrackGT1S,
    DisplayGT1S,
    StandbyAutoGT1S,
    M1Auto,
    M10Auto,
    P1Auto,
    P10Auto,
    P10M10Auto,
    M1AutoGT1S,
    M10AutoGT1S,
    P1AutoGT1S,
    P10AutoGT1S,
    P10M10AutoGT1S,
    M1Resp,
    P1Resp,
    P1M1Resp,
    P1M1RudderGain,
    M1Repeat,
    P1Repeat,
    M10Repeat,
    P10Repeat,
    M1M10PortTack,
    P1P10StbTack,
    P1M1P10M10Released,
}

// Keys sent by the remote control
const REMOTE_CONTROL_KEYS: [([u8; 2], Key); 16] = [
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
];

// Keys sent by an autopilot
const AUTOPILOT_KEYS: [([u8; 2], Key); 31] = [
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
];

impl Key {
    /// Some codes are used for a key of the remote control and for one of the autopilot.
    /// In that case the sender decides, all other codes are accepted from any sender.
    pub(crate) fn from_bytes(sender: u8, bytes: [u8; 2]) -> Option<Key> {
        let remote_control_key = find_value(&REMOTE_CONTROL_KEYS, bytes);
        let autopilot_key = find_value(&AUTOPILOT_KEYS, bytes);

        if sender == SENDER_REMOTE_CONTROL {
            remote_control_key.or(autopilot_key)
        } else {
            autopilot_key.or(remote_control_key)
        }
    }

    pub(crate) fn to_bytes(self) -> [u8; 2] {
        if REMOTE_CONTROL_KEYS.iter().any(|(_, key)| *key == self) {
            find_bytes(&REMOTE_CONTROL_KEYS, self)
        } else {
            find_bytes(&AUTOPILOT_KEYS, self)
        }
    }
}
