// Lookup in both directions for tables of (bytes, value)

pub(crate) fn find_value<T: Copy, const N: usize>(table: &[([u8; N], T)], bytes: [u8; N]) -> Option<T> {
    table.iter().find(|(entry, _)| *entry == bytes).map(|(_, value)| *value)
}

/// Panics if the value is missing in the table, so every enum value needs an entry
pub(crate) fn find_bytes<T: PartialEq, const N: usize>(table: &[([u8; N], T)], value: T) -> [u8; N] {
    table
        .iter()
        .find(|(_, entry)| *entry == value)
        .map(|(bytes, _)| *bytes)
        .expect("value is missing in lookup table")
}
