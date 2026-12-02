#[test]
fn ui() {
    // Run UI tests with logging enabled
    std::env::set_var("DEFMT_LOG", "trace");

    // only test error messages on the stable channel (nightly may change too often)
    if rustc_version::version_meta()
        .map(|meta| meta.channel == rustc_version::Channel::Stable)
        .unwrap_or(false)
        && std::env::var_os("SKIP_UI_TESTS").is_none()
    {
        let t = trybuild::TestCases::new();
        t.compile_fail("tests/ui/*.rs");

        t.pass("tests/basic_usage.rs");
        t.pass("tests/derive-bounds.rs");

        // `defmt::file!()` needs `proc_macro::Span::file`, stable since rustc 1.88
        if rustc_version::version_meta()
            .map(|meta| meta.semver.minor >= 88)
            .unwrap_or(false)
        {
            t.pass("tests/ui-pass/file.rs");
        }
    }
}
