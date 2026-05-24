//! Tiny library used as the test target for the patchwave →
//! GitHub Actions CI integration. The point isn't the code —
//! it's that real `cargo test` runs against real source on a
//! real CI runner, triggered by patchwave creating a tag.

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_two_plus_two() {
        assert_eq!(add(2, 2), 4);
    }

    /// Demo-only "force a failure" toggle so we can show the red
    /// path without editing source. Set `FORCE_FAIL=1` in the
    /// GitHub Actions workflow env to make CI go red.
    #[test]
    fn force_fail_when_env_set() {
        if std::env::var("FORCE_FAIL").is_ok() {
            panic!("FORCE_FAIL=1 — failing on purpose for demo");
        }
    }
}
