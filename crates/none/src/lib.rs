#![deny(warnings)]
#![forbid(unsafe_code)]

/// Placeholder library to bootstrap the workspace.
/// Keep this minimal; used by CI for `-p none`.
pub fn ping() -> &'static str {
    "dts-none"
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_ping() {
        assert_eq!(ping(), "dts-none");
    }
}
