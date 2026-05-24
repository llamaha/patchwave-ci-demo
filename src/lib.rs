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
    /// path without editing source. Set the `FORCE_FAIL` repo
    /// variable to any non-empty value (e.g. `1`) and the workflow
    /// will inject it into the test env.
    ///
    /// `is_ok()` is *not* a safe gate here: GitHub Actions expands
    /// `${{ vars.UNSET }}` to `""`, and `env:` then sets the var
    /// to an empty string, which `is_ok()` would treat as present.
    #[test]
    fn force_fail_when_env_set() {
        let force = std::env::var("FORCE_FAIL").unwrap_or_default();
        if !force.is_empty() {
            panic!("FORCE_FAIL={force} — failing on purpose for demo");
        }
    }
}
