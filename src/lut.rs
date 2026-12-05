pub fn neg() -> [u8; 256] {
    std::array::from_fn(|i| (255 - i) as u8)
}
