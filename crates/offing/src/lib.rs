//! CI gate demo.

/// Adds two numbers.
#[must_use]
pub const fn add(left: u32, right: u32) -> u32 {
    left + right
}

#[cfg(test)]
mod tests {
    #[test]
    fn adds() {
        assert_eq!(super::add(1, 2), 4);
    }
}
