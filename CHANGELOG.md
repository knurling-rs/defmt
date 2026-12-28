# Change Log

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](http://keepachangelog.com/)
and this project adheres to [Semantic Versioning](http://semver.org/).

# Cargo Workspaces

* [#1011](https://github.com/knurling-rs/defmt/pull/1011) Add a Cargo.lock to the root workspace to support reproducible binary crate builds such as `defmt-print`. Resolves [#1000](https://github.com/knurling-rs/defmt/pull/1000)

# Packages
We have several packages which live in this repository. Changes are tracked separately.

* [defmt](#defmt)
* [defmt-macros](#defmt-macros)
* [defmt-print](#defmt-print)
* [defmt-decoder](#defmt-decoder)
* [defmt-parser](#defmt-parser)
* [defmt-rtt](#defmt-rtt)
* [defmt-itm](#defmt-itm)
* [defmt-semihosting](#defmt-semihosting)
* [panic-probe](#panic-probe)
* [defmt-test](#defmt-test)
* [defmt-test-macros](#defmt-test-macros)
* [defmt-json-schema](#defmt-json-schema)
* [qemu-run](#qemu-run)
* [defmt-elf2table](#defmt-elf2table)
* [defmt-logger](#defmt-logger)

## defmt

> A highly efficient logging framework that targets resource-constrained devices, like microcontrollers

[defmt-next]: https://github.com/knurling-rs/defmt/compare/defmt-v1.3.0...main
[defmt-v1.3.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v1.3.0
[defmt-v1.2.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v1.2.0
[defmt-v1.1.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v1.1.1
[defmt-v1.1.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v1.1.0
[defmt-v1.0.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v1.0.1
[defmt-v1.0.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v1.0.0
[defmt-v0.3.101]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.3.101
[defmt-v0.3.100]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.3.100
[defmt-v0.3.10]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.3.10
[defmt-v0.3.9]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.3.9
[defmt-v0.3.8]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.3.8
[defmt-v0.3.7]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.3.7
[defmt-v0.3.6]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.3.6
[defmt-v0.3.5]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.3.5
[defmt-v0.3.4]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.3.4
[defmt-v0.3.3]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.3.3
[defmt-v0.3.2]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.3.2
[defmt-v0.3.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.3.1
[defmt-v0.3.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.3.0
[defmt-v0.2.3]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.2.3
[defmt-v0.2.2]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.2.2
[defmt-v0.2.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.2.1
[defmt-v0.2.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.2.0
[defmt-v0.1.3]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.1.3
[defmt-v0.1.2]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.1.2
[defmt-v0.1.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.1.1
[defmt-v0.1.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-v0.1.0

### [defmt-next]

### [defmt-v1.3.0] (2026-12-07)

* [#1109](https://github.com/knurling-rs/defmt/pull/1109) Optimize enum encoding to reduce code size
* [#1110](https://github.com/knurling-rs/defmt/pull/1110) Release and panic with a single call in panicking macros to save space.
* [#1128](https://github.com/knurling-rs/defmt/pull/1128) Implement `Format` for `core::task` types.
* [#879](https://github.com/knurling-rs/defmt/pull/879) Load string indices with inline asm to save space on ARMv7+

### [defmt-v1.2.0] (2026-10-15)

* [#1106](https://github.com/knurling-rs/defmt/pull/1106) Bump the embedded MSRV to Rust 1.81 (Ferrocene 24.11).
* [#1091](https://github.com/knurling-rs/defmt/pull/1091) Allow inner modules to decrease env filter verbosity
* [#1039](https://github.com/knurling-rs/defmt/pull/1039) Add support for `PanicInfo::message` if the message is a static string.
* [#1089](https://github.com/knurling-rs/defmt/pull/1089) Retain timestamp and bitflags metadata when linking without `defmt.x`.
* [#1068](https://github.com/knurling-rs/defmt/pull/1068) Adding `Format` impl for `core::str` errors
* [#1096](https://github.com/knurling-rs/defmt/pull/1096) Implement `Format` for `alloc` Errors

### [defmt-v0.3.101] (2026-10-15)

* [#1106](https://github.com/knurling-rs/defmt/pull/1106) Bump the embedded MSRV to Rust 1.81 (Ferrocene 24.11).

### [defmt-v1.1.1] (2026-06-26)

* [#1070](https://github.com/knurling-rs/defmt/pull/1070) Swap from `proc-macro-error2` to `syn::Error`

### [defmt-v1.1.0] (2026-05-12)

* [#974](https://github.com/knurling-rs/defmt/pull/974) Ensure typechecking is still performed on disabled log statement.
* [#960](https://github.com/knurling-rs/defmt/pull/960) Fix `Format` not accepting multiple helper attribute instances
* [#937](https://github.com/knurling-rs/defmt/pull/937) add support for `#[defmt(transparent)]` on `Format` derive
* [#959](https://github.com/knurling-rs/defmt/pull/959) Missing "unstable-test" cfg in tests module
* [#956](https://github.com/knurling-rs/defmt/pull/956) Link `LICENSE-*` in the crate folder
* [#955](https://github.com/knurling-rs/defmt/pull/955) Allow using the `defmt/alloc` feature on bare metal ESP32-S2
* [#972](https://github.com/knurling-rs/defmt/pull/972) Fix logic bug in env_filter
* [#1007](https://github.com/knurling-rs/defmt/pull/1007) `defmt`: impl `Format` for `core::fmt::Error`
* [#983](https://github.com/knurling-rs/defmt/pull/983) Add `Format` implementation for `core::num::Wrapping<T>`
* [#1022](https://github.com/knurling-rs/defmt/pull/1022) Re-fix accidental breaking change in `Format` macro
* [#1041](https://github.com/knurling-rs/defmt/pull/1041) Ignore RUSTSEC-2026-0009
* [#1052](https://github.com/knurling-rs/defmt/pull/1052) Pin UI tests to host MSRV

### [defmt-v1.0.1] (2025-04-01)

* [#954](https://github.com/knurling-rs/defmt/pull/954) Fix accidental breaking change in `Format` macro

### [defmt-v1.0.0] (2025-04-01)

* [#909](https://github.com/knurling-rs/defmt/pull/909) First 1.0 stable release :tada:
* [#938](https://github.com/knurling-rs/defmt/pull/938) Emit `option_env!("DEFMT_LOG")` so rustc depinfo can track it
* [#935](https://github.com/knurling-rs/defmt/pull/935) Add note in book's setup chapter to clarify staticlib setup
* [#914](https://github.com/knurling-rs/defmt/pull/914) Add cargo-deny as a CI action to check crate security and licensing

### [defmt-v0.3.100] (2025-04-01)

* [#909](https://github.com/knurling-rs/defmt/pull/909) Re-exports defmt-1.0.0

### [defmt-v0.3.10] (2024-11-29)

* [#902](https://github.com/knurling-rs/defmt/pull/902) Minor change to Format impl for `core::panic::PanicInfo`, eliding a lifetime specifier to satisfy Clippy 1.83.
* [#899](https://github.com/knurling-rs/defmt/pull/899) Pin the defmt-macro crate to avoid incompatible versions being used together

### [defmt-v0.3.9] (2024-11-27)

* [#889](https://github.com/knurling-rs/defmt/pull/889) Add script for book hosting
* [#887](https://github.com/knurling-rs/defmt/pull/887) Fix interning example in the book
* [#884](https://github.com/knurling-rs/defmt/pull/884) Upgrade dependencies: notify is now at v7, thiserror is now at v2
* [#883](https://github.com/knurling-rs/defmt/pull/883) Mark decoder and parser not as unstable anymore
* [#880](https://github.com/knurling-rs/defmt/pull/880) Merge function calls emitted by the macro to save space.
* [#874](https://github.com/knurling-rs/defmt/pull/874) `defmt`: Fix doc test
* [#872](https://github.com/knurling-rs/defmt/pull/872) `defmt`: Add `expect!` as alias for `unwrap!` for discoverability
* [#871](https://github.com/knurling-rs/defmt/pull/871) Set MSRV to Rust 1.76
* [#869](https://github.com/knurling-rs/defmt/pull/869) `macros`: Add missing type hints
* [#865](https://github.com/knurling-rs/defmt/pull/865) `defmt`: Replace proc-macro-error with proc-macro-error2
* [#858](https://github.com/knurling-rs/defmt/pull/858) `defmt`: Implement "passthrough" trait impls for `*2Format` wrappers
* [#857](https://github.com/knurling-rs/defmt/pull/857) Add an octal display hint (`:o`)
* [#856](https://github.com/knurling-rs/defmt/pull/856) `defmt`: Add a `Format` impl for `PanicInfo` and related types.
* [#852](https://github.com/knurling-rs/defmt/pull/852) `CI`: Update mdbook to v0.4.40
* [#848](https://github.com/knurling-rs/defmt/pull/848) `decoder`: add optional one-line format
* [#847](https://github.com/knurling-rs/defmt/pull/847) `decoder`: Fix log format width specifier not working as expected
* [#845](https://github.com/knurling-rs/defmt/pull/845) `decoder`: fix println!() records being printed with formatting
* [#843](https://github.com/knurling-rs/defmt/pull/843) `defmt`: Sort IDs of log msgs by severity to allow runtime filtering by severity
* [#822](https://github.com/knurling-rs/defmt/pull/822) `CI`: Run `cargo semver-checks` on every PR

### [defmt-v0.3.8] (2024-05-17)

* [#840](https://github.com/knurling-rs/defmt/pull/840) `defmt`: Support pre-1.77
* [#839](https://github.com/knurling-rs/defmt/pull/839) `CI`: Fix tests
* [#838](https://github.com/knurling-rs/defmt/pull/838) `defmt`: Switch to Cargo instruction compatible with older versions of Cargo

### [defmt-v0.3.7] (2024-05-13 (yanked))

* [#831](https://github.com/knurling-rs/defmt/pull/831) `CI`: Fix CI
* [#830](https://github.com/knurling-rs/defmt/pull/830) `book`: Add section about feature-gated derive Format
* [#821](https://github.com/knurling-rs/defmt/pull/821) Clean up
* [#813](https://github.com/knurling-rs/defmt/pull/813) doc: add note for the alloc feature flag
* [#812](https://github.com/knurling-rs/defmt/pull/812) `defmt`: Add a feature to stop linking a default panic handler
* [#811](https://github.com/knurling-rs/defmt/pull/811) `book`: Add some examples for byte slice/array hints as well
* [#805](https://github.com/knurling-rs/defmt/pull/805) `defmt`: Drop ip_in_core feature and re-enable nightly snapshot tests

### [defmt-v0.3.6] (2024-02-05)

* [#804](https://github.com/knurling-rs/defmt/pull/804) `CI`: Remove mdbook strategy
* [#803](https://github.com/knurling-rs/defmt/pull/803) `CI`: Disable nightly qemu-snapshot tests
* [#789](https://github.com/knurling-rs/defmt/pull/789) `defmt`: Add support for new time-related display hints

### [defmt-v0.3.5] (2023-06-19)

* [#758](https://github.com/knurling-rs/defmt/pull/758) `defmt-print`: Tidy up
* [#757](https://github.com/knurling-rs/defmt/pull/757) `defmt-print`: Allow reading from a tcp port
* [#756](https://github.com/knurling-rs/defmt/pull/756) `CI`: Switch from bors to merge queue
* [#753](https://github.com/knurling-rs/defmt/pull/753) `demft` Add `Format` impls for `core::ptr::NonNull` and `fn(Args...) -> Ret` (up to 12 arguments)

### [defmt-v0.3.4] (2023-04-05)

* [#747](https://github.com/knurling-rs/defmt/pull/747) Bump wire version

### [defmt-v0.3.3] (2023-03-29 (yanked))

* [#744](https://github.com/knurling-rs/defmt/pull/744) `defmt-parser`: Clean and simplify
* [#743](https://github.com/knurling-rs/defmt/pull/743) `defmt-parser`: Simplify tests with `rstest`
* [#740](https://github.com/knurling-rs/defmt/pull/740) Snapshot tests for `core::net`
* [#739](https://github.com/knurling-rs/defmt/pull/739) `xtask`: Clean up
* [#737](https://github.com/knurling-rs/defmt/pull/737) `panic-probe`: Add `hard_fault()` for use in `defmt::panic_handler`
* [#733](https://github.com/knurling-rs/defmt/pull/733) `defmt`: Add formatting for `core::net` with the `ip_in_core` feature
* [#734](https://github.com/knurling-rs/defmt/pull/734) `defmt`: Raw pointers now print as `0x1234` instead of `1234`
* [#735](https://github.com/knurling-rs/defmt/pull/735) `defmt-parser`: Switch to using an enum for errors, and add some help text pointing you to the defmt docs if you use the wrong type specifier in a format string.

### [defmt-v0.3.2] (2022-05-31)

* [#669](https://github.com/knurling-rs/defmt/pull/669) Refine docs for `--json` flag

### [defmt-v0.3.1] (2022-03-10)

#### Added

* [#662](https://github.com/knurling-rs/defmt/pull/662) `#[derive(Format)]` now accepts attribute fields to format fields using the `Debug2Format` adapter instead of a `Format` implementation.
* [#661](https://github.com/knurling-rs/defmt/pull/661) Add tests for Cell types
* [#656](https://github.com/knurling-rs/defmt/pull/656) Implement `defmt::Format` for `Cell` and `RefCell`
* [#630](https://github.com/knurling-rs/defmt/pull/630) Add test instructions to README.md

#### Changed

* [#659](https://github.com/knurling-rs/defmt/pull/659) mark extern::acquire() and extern::release() as unsafe. this is not a breaking change; this is an internal API
* [#640](https://github.com/knurling-rs/defmt/pull/640) use crate [critical-section](https://crates.io/crates/critical-section) in defmt-rtt
* [#634](https://github.com/knurling-rs/defmt/pull/634) update ELF parsing dependencies
* [#633](https://github.com/knurling-rs/defmt/pull/633) make RTT buffer size configurable
* [#626](https://github.com/knurling-rs/defmt/pull/626) Make errror message more meaningful in case of version-mismatch

### [defmt-v0.3.0] (2021-11-09)

* [#618](https://github.com/knurling-rs/defmt/pull/618) Support #[ignore] attribute in defmt_test
* [#621](https://github.com/knurling-rs/defmt/pull/621) Readme Diagram: Replace duplicate defmt-itm with defmt-rtt
* [#617](https://github.com/knurling-rs/defmt/pull/617) Add display hint to output `u64` as ISO8601 time
* [#620](https://github.com/knurling-rs/defmt/pull/620) Tidy up: remove unused code and dependencies
* [#619](https://github.com/knurling-rs/defmt/pull/619) Update all crates to rust edition 2021! 🎉
* [#610](https://github.com/knurling-rs/defmt/pull/610) `defmt-print`: Log if malformed frame gets skipped
* [#547](https://github.com/knurling-rs/defmt/pull/547) Migration guide `v0.2.x` to `v0.3.0`
* [#604](https://github.com/knurling-rs/defmt/pull/604) defmt-test: `#[cfg(test)]` the `#[defmt_test::tests]` module
* [#616](https://github.com/knurling-rs/defmt/pull/616) Update user guide part of the book
* [#615](https://github.com/knurling-rs/defmt/pull/615) Document how to deal with backward compatibility breakage
* [#614](https://github.com/knurling-rs/defmt/pull/614) Bugfix: decoder breaks with pipe symbol
* [#605](https://github.com/knurling-rs/defmt/pull/605) Properly handle the `off` pseudo-level in presence of nested logging directives
* [#611](https://github.com/knurling-rs/defmt/pull/611) Fix `cargo doc`-warnings
* [#608](https://github.com/knurling-rs/defmt/pull/608) `decoder`: Fix that `defmt::println!` shows leading space when timestamps are disabled
* [#601](https://github.com/knurling-rs/defmt/pull/601) Move crate `defmt` to `defmt/`
* [#600](https://github.com/knurling-rs/defmt/pull/600) Run snapshot & backcompat tests in dev mode only
* [#519](https://github.com/knurling-rs/defmt/pull/519) Target-side `env_logger`-like env filter
* [#592](https://github.com/knurling-rs/defmt/pull/592) xtask: add backward compability test
* [#598](https://github.com/knurling-rs/defmt/pull/598) `defmt-print`: Recover from decoding-errors
* [#569](https://github.com/knurling-rs/defmt/pull/569) Add defmt `println!` macro
* [#580](https://github.com/knurling-rs/defmt/pull/580) Structure `defmt::export`
* [#594](https://github.com/knurling-rs/defmt/pull/594) panic-probe: use UDF instruction on nested panics
* [#591](https://github.com/knurling-rs/defmt/pull/591) Remove timestamps from snapshot test
* [#585](https://github.com/knurling-rs/defmt/pull/585) Add xtask option to run a single snapshot test by name
* [#589](https://github.com/knurling-rs/defmt/pull/589) Implement `Format` for arrays of any length
* [#587](https://github.com/knurling-rs/defmt/pull/587) Tweak inline attributes to remove machine code duplication
* [#574](https://github.com/knurling-rs/defmt/pull/574) Refactor rtt [1/2]
* [#584](https://github.com/knurling-rs/defmt/pull/584) Remove outdated doc "you may only call write! once"
* [#581](https://github.com/knurling-rs/defmt/pull/581) Add impl for `alloc::Layout`
* [#579](https://github.com/knurling-rs/defmt/pull/579) defmt-rtt: fix check for blocking RTT
* [#577](https://github.com/knurling-rs/defmt/pull/577) Fix typo in `cfg` of encoding-feature-`compile_error!`
* [#578](https://github.com/knurling-rs/defmt/pull/578) `qemu`: Allow dead code
* [#550](https://github.com/knurling-rs/defmt/pull/550) Added `defmt::flush()`
* [#570](https://github.com/knurling-rs/defmt/pull/570) Support referring to `Self` in bitflags constants
* [#568](https://github.com/knurling-rs/defmt/pull/568) Encoding docs.
* [#564](https://github.com/knurling-rs/defmt/pull/564) Make order of bitflags values deterministic
* [#561](https://github.com/knurling-rs/defmt/pull/561) Remove unused cortex-m-rt in panic-probe a=Dirbaio
* [#562](https://github.com/knurling-rs/defmt/pull/562) Remove call to fill in user survey from `README`
* [#560](https://github.com/knurling-rs/defmt/pull/560) Update cortex-m-rt crate from `0.6` to `0.7`
* [#557](https://github.com/knurling-rs/defmt/pull/557) Add impl for TryFromSliceError
* [#556](https://github.com/knurling-rs/defmt/pull/556) Add impl for TryFromIntError
* [#551](https://github.com/knurling-rs/defmt/pull/551) Display git version & date to introduction section
* [#540](https://github.com/knurling-rs/defmt/pull/540) Separate "crate version" from "wire format version
* [#545](https://github.com/knurling-rs/defmt/pull/545) Revert "`build.rs`: Obtain version from macro; simplify"
* [#539](https://github.com/knurling-rs/defmt/pull/539) Add optional rzCOBS encoding+framing
* [#518](https://github.com/knurling-rs/defmt/pull/518) `build.rs`: Obtain version from macro; simplify
* [#543](https://github.com/knurling-rs/defmt/pull/543) `CI`: Temporarily drop backward-compatibility check
* [#542](https://github.com/knurling-rs/defmt/pull/542) `snapshot-tests`: Test alternate hint for bitfields
* [#538](https://github.com/knurling-rs/defmt/pull/538) Fix wrong bit count in comment.
* [#537](https://github.com/knurling-rs/defmt/pull/537) `snapshot-tests`: Delete `:?` hint without impact
* [#531](https://github.com/knurling-rs/defmt/pull/531) refactor the `macros` crate
* [#534](https://github.com/knurling-rs/defmt/pull/534) Attribute test progress message to the test in question;
* [#535](https://github.com/knurling-rs/defmt/pull/535) Don't print leading space when timestamp is absent
* [#529](https://github.com/knurling-rs/defmt/pull/529) Refactor user-guide of `book`
* [#528](https://github.com/knurling-rs/defmt/pull/528) Support bitflags
* [#533](https://github.com/knurling-rs/defmt/pull/533) Adds add for user survey into readme.
* [#527](https://github.com/knurling-rs/defmt/pull/527) `book`: Add logo and support text to introduction
* [#526](https://github.com/knurling-rs/defmt/pull/526) `decoder`: Simplify tests
* [#359](https://github.com/knurling-rs/defmt/pull/359) Implement precedence of inner display hint
* [#523](https://github.com/knurling-rs/defmt/pull/523) Minimize dependencies
* [#508](https://github.com/knurling-rs/defmt/pull/508) [5/n] Format trait v2
* [#522](https://github.com/knurling-rs/defmt/pull/522) Replace `µs` hint with `us`
* [#521](https://github.com/knurling-rs/defmt/pull/521) [3/n] Remove u24
* [#516](https://github.com/knurling-rs/defmt/pull/516) `xtask`: Only install additional targets for tests that require them
* [#512](https://github.com/knurling-rs/defmt/pull/512) Add overwrite option for xtask cross results.
* [#514](https://github.com/knurling-rs/defmt/pull/514) extend raw pointer implementation to include !Format types
* [#513](https://github.com/knurling-rs/defmt/pull/513) book/duplicates.md: discriminator -> disambiguator
* [#507](https://github.com/knurling-rs/defmt/pull/507) [2/n] - Remove code-size-costly optimizations
* [#505](https://github.com/knurling-rs/defmt/pull/505) [1/n] - Logger trait v2.

### [defmt-v0.2.3] (2021-06-17)

#### Added

* [#499](https://github.com/knurling-rs/defmt/pull/499) Illustrate structure of the defmt crates
* [#503](https://github.com/knurling-rs/defmt/pull/503) Add alternate hint ('#')
* [#509](https://github.com/knurling-rs/defmt/pull/509) `impl Format for NonZero*`

#### Changed

* [#488](https://github.com/knurling-rs/defmt/pull/488) Structure `impl Format`s into multiple files
* [#496](https://github.com/knurling-rs/defmt/pull/496) Bump build-dep `semver` to `1.0`
* [#489](https://github.com/knurling-rs/defmt/pull/489) Structure lib
* [#500](https://github.com/knurling-rs/defmt/pull/500) book: fix leftover old formatting syntax; typos
* [#510](https://github.com/knurling-rs/defmt/pull/510) `CI`: Don't install MacOS dependency which is included by default

#### Fixed

* [#497](https://github.com/knurling-rs/defmt/pull/497) `macros`: match unused vars if logging is disabled

### [defmt-v0.2.2] (2021-05-20)

#### Added

* [#446](https://github.com/knurling-rs/defmt/pull/446) Add usage examples for `Debug2Format`, `Display2Format`
* [#464](https://github.com/knurling-rs/defmt/pull/464) `impl<T> Format for {*const, *mut} T where T: Format + ?Sized`
* [#472](https://github.com/knurling-rs/defmt/pull/472) `impl Format for` the core::{iter, ops, slice} structs
* [#473](https://github.com/knurling-rs/defmt/pull/473) `impl Format for` all the `Cow`s
* [#478](https://github.com/knurling-rs/defmt/pull/478) add `dbg!` macro

#### Changed

* [#477](https://github.com/knurling-rs/defmt/pull/477) Disable logging calls via conditional compilation when all defmt features are disabled

### [defmt-v0.2.1] (2021-03-08)

#### Added

* [#403](https://github.com/knurling-rs/defmt/pull/403) Add knurling logo to API docs

#### Fixed

* [#413](https://github.com/knurling-rs/defmt/pull/413) Fix docs-rs build, by disabling feature "unstable-test"
* [#427](https://github.com/knurling-rs/defmt/pull/427) Drop outdated note about `defmt v0.2.0` from book

### [defmt-v0.2.0] (2021-02-19)

#### Added

* [#284](https://github.com/knurling-rs/defmt/pull/284) Implement support for `i128` and `u128` types
* [#291](https://github.com/knurling-rs/defmt/pull/291) Allows using `defmt` on x86 platforms by making the test suite use an internal Cargo feature
* [#293](https://github.com/knurling-rs/defmt/pull/293) Make `defmt` attributes forward input attributes
* [#294](https://github.com/knurling-rs/defmt/pull/294) Permits `use` items inside `#[defmt_test::tests]` modules
* [#296](https://github.com/knurling-rs/defmt/pull/296) Allows skipping the `defmt` version check in order to make development easier
* [#302](https://github.com/knurling-rs/defmt/pull/302) `derive(Format)` now supports more than 256 variants
* [#304](https://github.com/knurling-rs/defmt/pull/304) impl `Format` for `char`s
* [#313](https://github.com/knurling-rs/defmt/pull/313) Add display hints
* [#323](https://github.com/knurling-rs/defmt/pull/323) Merge `Uxx(u64)` (`Ixx(i64)`) and `U128(u128)` (`u128(i128)`) data variants
* [#327](https://github.com/knurling-rs/defmt/pull/327) `impl<T> Format for PhantomData<T>`
* [#329](https://github.com/knurling-rs/defmt/pull/329) Document safety of implementation detail functions
* [#335](https://github.com/knurling-rs/defmt/pull/335) Add the `defmt-itm` crate
* [#338](https://github.com/knurling-rs/defmt/pull/338) Add `defmt-logger` and `defmt-print` crates
* [#343](https://github.com/knurling-rs/defmt/pull/343) Customizable timestamps
* [#347](https://github.com/knurling-rs/defmt/pull/347) Document the grammar of `defmt`s current format parameter syntax
* [#351](https://github.com/knurling-rs/defmt/pull/351) Allow tools to distinguish user-controlled format strings from generated ones
* [#354](https://github.com/knurling-rs/defmt/pull/354) Add `f64` support
* [#376](https://github.com/knurling-rs/defmt/pull/376) Make `defmt-logger` more configurable, remove `probe-run` strings
* [#377](https://github.com/knurling-rs/defmt/pull/377) `defmt-test`: support returning `Result` from tests
* [#382](https://github.com/knurling-rs/defmt/pull/382) `impl Format for Infallible`
* [#391](https://github.com/knurling-rs/defmt/pull/391) `impl Format for core::time::Duration`

#### Changed

* [#297](https://github.com/knurling-rs/defmt/pull/297) Improves the output formatting and includes a progress indicator
* [#299](https://github.com/knurling-rs/defmt/pull/299) Test embedded test runner (`defmt-test`) as part of our CI setup
* [#300](https://github.com/knurling-rs/defmt/pull/300) `#[derive]` now uses built-in primitive formatting for primitive references
* [#303](https://github.com/knurling-rs/defmt/pull/303) Employ the help of [bors]
* [#305](https://github.com/knurling-rs/defmt/pull/305) `Formatter` is now passed by value, i.e. consumed during formatting
* [#308](https://github.com/knurling-rs/defmt/pull/308) compile-fail test new `Formatter` move semantics
* [#312](https://github.com/knurling-rs/defmt/pull/312) `str` fields in structs are now treated as a native type by the encoder instead of going through the `Format` trait
* [#325](https://github.com/knurling-rs/defmt/pull/325) Update our UI tests to work with the latest stable release
* [#331](https://github.com/knurling-rs/defmt/pull/331) Add more compile-fail tests
* [#332](https://github.com/knurling-rs/defmt/pull/332) Improve `Format` trait docs
* [#333](https://github.com/knurling-rs/defmt/pull/333) Hide `Formatter`'s `inner` field
* [#334](https://github.com/knurling-rs/defmt/pull/334) Fix dead link in parser docs
* [#337](https://github.com/knurling-rs/defmt/pull/337) Improve diagnostics on double `write!`
* [#339](https://github.com/knurling-rs/defmt/pull/339) Make leb64 encoding fully safe (while at the same time reducing its code footprint)
* [#340](https://github.com/knurling-rs/defmt/pull/340) Stream `core::fmt` adapters
* [#345](https://github.com/knurling-rs/defmt/pull/345) Reduce code size by avoiding 64-bit arithmetic in LEB encoding
* [#350](https://github.com/knurling-rs/defmt/pull/350) `panic-probe` now uses `defmt`s `Display2Format` to log panic messages. In consequence, panic messages won't get truncated anymore.
* [#355](https://github.com/knurling-rs/defmt/pull/355) Clarify the docs on `Write::write`
* [#352](https://github.com/knurling-rs/defmt/pull/352) Do not display full version with `--help`. Thanks to [Javier-varez]!
* [#354](https://github.com/knurling-rs/defmt/pull/354) Support `f64` floating point numbers.
* [#355](https://github.com/knurling-rs/defmt/pull/355) Clarify docs on `Write::write`.
* [#363](https://github.com/knurling-rs/defmt/pull/363) Improve test coverage on basic `defmt` usage on `std` rust
* [#364](https://github.com/knurling-rs/defmt/pull/364) Split firmware code into separate workspace
* [#368](https://github.com/knurling-rs/defmt/pull/368) `defmt-itm`: Raise compile error on `armv6m`
* [#369](https://github.com/knurling-rs/defmt/pull/369) Move `bors.toml` to `.github/`
* [#371](https://github.com/knurling-rs/defmt/pull/371) Link to git version of `defmt` book
* [#372](https://github.com/knurling-rs/defmt/pull/372) Update `Printers` section in `defmt` book
* [#373](https://github.com/knurling-rs/defmt/pull/373) Improve information in `Cargo.toml`
* [#379](https://github.com/knurling-rs/defmt/pull/379) Make link to `defmt` book clickable
* [#380](https://github.com/knurling-rs/defmt/pull/380) Merge crates `elf2table` and `logger` into `decoder`
* [#383](https://github.com/knurling-rs/defmt/pull/383) `defmt-test`: Modify attributes in place and handle `#[cfg]`
* [#384](https://github.com/knurling-rs/defmt/pull/384) pin unstable path dependencies
* [#385](https://github.com/knurling-rs/defmt/pull/385) defmt_decoder: Skip allocation of datastructure for raw symbols of the table entries in `fn get_locations`
* [#386](https://github.com/knurling-rs/defmt/pull/386), [#392](https://github.com/knurling-rs/defmt/pull/392) Refactor decoder
  * rename `mod logger` to `log`
  * make `fn parse_*`, `fn get_locations`, `fn decode` methods of `struct Table`
  * various simplifications and restructuring of internal code
* [#387](https://github.com/knurling-rs/defmt/pull/387) CI: bump timeout to 20 minutes
* [#389](https://github.com/knurling-rs/defmt/pull/389) defmt_decoder: Bump deps `object` and `gimli`

#### Fixed

* [#301](https://github.com/knurling-rs/defmt/pull/301) Fix the nightly builds after a `linked_list_allocator` feature change
* [#310](https://github.com/knurling-rs/defmt/pull/310), [#311](https://github.com/knurling-rs/defmt/pull/311) remove the runtime check (and matching tests) if the `write!` macro was called multiple times as this can no longer happen since `write!` now consumes the `Formatter` due to [#305](https://github.com/knurling-rs/defmt/pull/305).
* [#321](https://github.com/knurling-rs/defmt/pull/321) ASCII hint (`:a`) is now respected when used together with the `Format` trait (`=?` and `=[?]`).
* [#342](https://github.com/knurling-rs/defmt/pull/342) Fix a data corruption issue when using `bool`s in `write!`
* [#357](https://github.com/knurling-rs/defmt/pull/357) Fix issue preventing `defmt` from compiling on MacOS.

### [defmt-v0.1.3] (2020-11-30)

#### Fixed

* [#290](https://github.com/knurling-rs/defmt/pull/290) fixed cross compilation to ARMv6-M and other targets that have no CAS (Compare-and-Swap)
  primitives when the "alloc" feature is enabled

### [defmt-v0.1.2] (2020-11-26)

#### Added

* [#263](https://github.com/knurling-rs/defmt/pull/263) [#276](https://github.com/knurling-rs/defmt/pull/276) add and document `write!` macro
* [#273](https://github.com/knurling-rs/defmt/pull/273) [#280](https://github.com/knurling-rs/defmt/pull/280) add and document `unwrap!` macro
* [#266](https://github.com/knurling-rs/defmt/pull/266) add `panic!`-like and `assert!`-like macros which will log the panic message using `defmt` and then call `core::panic!` (by default)
* [#267](https://github.com/knurling-rs/defmt/pull/267), [#281](https://github.com/knurling-rs/defmt/pull/281) add `Debug2Format` and `Display2Format` adapters
* [#279](https://github.com/knurling-rs/defmt/pull/279) started adding notes about feature availability (e.g. "defmt 0.1.2 and up")

#### Changed

* [#257](https://github.com/knurling-rs/defmt/pull/257) code size optimizations
* [#265](https://github.com/knurling-rs/defmt/pull/265) updated the 'how we deal with duplicated format strings' section of our [implementation notes]

[implementation notes]: https://defmt.ferrous-systems.com/design.html

#### Fixed

* [#264](https://github.com/knurling-rs/defmt/pull/264) `probe-run` doesn't panic if log message is not UTF-8
* [#269](https://github.com/knurling-rs/defmt/pull/269) fixes compiler error that was thrown when using `defmt::panic` within e.g. a match expression
* [#272](https://github.com/knurling-rs/defmt/pull/272) braces in format args passed to the new `defmt::panic!` and `defmt::assert!` macros do not cause unexpected errors anymore

### [defmt-v0.1.1] (2020-11-16)

#### Fixed

* [#259](https://github.com/knurling-rs/defmt/pull/259) crates.io version of `defmt` crates no longer require `git` to be built

### [defmt-v0.1.0] (2020-11-11)

Initial release

## defmt-macros

> Macros for [defmt](#defmt)

[defmt-macros-next]: https://github.com/knurling-rs/defmt/compare/defmt-macros-v1.3.0...main
[defmt-macros-v1.3.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v1.3.0
[defmt-macros-v1.2.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v1.2.0
[defmt-macros-v1.1.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v1.1.1
[defmt-macros-v1.1.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v1.1.0
[defmt-macros-v1.0.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v1.0.1
[defmt-macros-v1.0.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v1.0.0
[defmt-macros-v0.4.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.4.0
[defmt-macros-v0.3.10]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.3.10
[defmt-macros-v0.3.9]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.3.9
[defmt-macros-v0.3.8]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.3.8
[defmt-macros-v0.3.7]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.3.7
[defmt-macros-v0.3.6]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.3.6
[defmt-macros-v0.3.5]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.3.5
[defmt-macros-v0.3.4]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.3.4
[defmt-macros-v0.3.3]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.3.3
[defmt-macros-v0.3.2]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.3.2
[defmt-macros-v0.3.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.3.1
[defmt-macros-v0.3.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.3.0
[defmt-macros-v0.2.3]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.2.3
[defmt-macros-v0.2.2]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.2.2
[defmt-macros-v0.2.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.2.1
[defmt-macros-v0.2.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.2.0
[defmt-macros-v0.1.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.1.1
[defmt-macros-v0.1.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-macros-v0.1.0

### [defmt-macros-next]

### [defmt-macros-v1.3.0] (2026-12-07)

* [#1117](https://github.com/knurling-rs/defmt/pull/1117) Fix `#[derive(Format)]` enums with exactly 256 or 65536 variants encoding a wider discriminant than the decoder reads

### [defmt-macros-v1.2.0] (2026-10-15)

* [#1084](https://github.com/knurling-rs/defmt/pull/1084) Report a format string that a future release will reject, such as `}{{}`, as a deprecation warning at the macro call site.
* [#1091](https://github.com/knurling-rs/defmt/pull/1091) Allow inner modules to decrease env filter verbosity
* [#1089](https://github.com/knurling-rs/defmt/pull/1089) Retain timestamp and bitflags metadata when linking without `defmt.x`.
* [#1106](https://github.com/knurling-rs/defmt/pull/1106) Bump the embedded MSRV to Rust 1.81 (Ferrocene 24.11).

### [defmt-macros-v1.1.1] (2026-06-26)

* [#1070](https://github.com/knurling-rs/defmt/pull/1070) Swap from `proc-macro-error2` to `syn::Error`

### [defmt-macros-v1.1.0] (2026-05-12)

* [#1044](https://github.com/knurling-rs/defmt/pull/1044): Add support for `bound` attribute via a `#[defmt(bound(T: MyCustomBound))]`
* [#956](https://github.com/knurling-rs/defmt/pull/956): Link LICENSE-* in the crate folder

### [defmt-macros-v1.0.1] (2025-04-01)

* [#954](https://github.com/knurling-rs/defmt/pull/954): Fix accidental breaking change in `Format` macro

### [defmt-macros-v1.0.0] (2025-04-01)

* [#948](https://github.com/knurling-rs/defmt/pull/948) Add support for specifying the `defmt` crate path for the `Format` derive via a `#[defmt(crate = path )]` helper attribute
* [#909](https://github.com/knurling-rs/defmt/pull/909) First 1.0 stable release :tada:

### [defmt-macros-v0.4.0] (2024-11-29)

* [#899](https://github.com/knurling-rs/defmt/pull/899) Just a major version bump to stop it being used by older defmt versions.

### [defmt-macros-v0.3.10] (2024-11-27)

### [defmt-macros-v0.3.9] (2024-05-14)

* [#835](https://github.com/knurling-rs/defmt/pull/835) `macros`: Fix some `defmt` crate name usage

### [defmt-macros-v0.3.8] (2024-05-13)

### [defmt-macros-v0.3.7] (2024-03-05)

### [defmt-macros-v0.3.6] (2023-08-01)

### [defmt-macros-v0.3.5] (2023-05-05)

* [#750](https://github.com/knurling-rs/defmt/pull/750) Add support for decoding wire format version 3

### [defmt-macros-v0.3.4] (2023-03-29)

### [defmt-macros-v0.3.3] (2022-10-07)

### [defmt-macros-v0.3.2] (2022-03-10)

### [defmt-macros-v0.3.1] (2021-11-26)

### [defmt-macros-v0.3.0] (2021-11-26)

### [defmt-macros-v0.2.3] (2021-06-21)

### [defmt-macros-v0.2.2] (2021-06-01)

### [defmt-macros-v0.2.1] (2021-05-21)

### [defmt-macros-v0.2.0] (2021-02-19)

### [defmt-macros-v0.1.1] (2020-11-26)

### [defmt-macros-v0.1.0] (2020-11-30)

Initial release

## defmt-print

> A tool that decodes defmt logs and prints them to the console

[defmt-print-next]: https://github.com/knurling-rs/defmt/compare/defmt-print-v1.3.0...main
[defmt-print-v1.3.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v1.3.0
[defmt-print-v1.2.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v1.2.0
[defmt-print-v1.1.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v1.1.0
[defmt-print-v1.0.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v1.0.0
[defmt-print-v0.3.13]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v0.3.13
[defmt-print-v0.3.12]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v0.3.12
[defmt-print-v0.3.11]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v0.3.11
[defmt-print-v0.3.10]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v0.3.10
[defmt-print-v0.3.9]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v0.3.9
[defmt-print-v0.3.8]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v0.3.8
[defmt-print-v0.3.7]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v0.3.7
[defmt-print-v0.3.6]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v0.3.6
[defmt-print-v0.3.5]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v0.3.5
[defmt-print-v0.3.4]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v0.3.4
[defmt-print-v0.3.3]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v0.3.3
[defmt-print-v0.3.2]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v0.3.2
[defmt-print-v0.3.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v0.3.1
[defmt-print-v0.2.2]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v0.2.2
[defmt-print-v0.2.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v0.2.1
[defmt-print-v0.2.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-print-v0.2.0

### [defmt-print-next]

### [defmt-print-v1.3.0] (2026-12-07)

* [#1146](https://github.com/knurling-rs/defmt/pull/1146) Update `defmt-decoder` to 1.3.0.

### [defmt-print-v1.2.0] (2026-10-15)

* [#1095](https://github.com/knurling-rs/defmt/pull/1095) Exit on EOF instead of busy-looping when the serial device is unplugged or the tcp connection is closed

### [defmt-print-v1.1.0] (2026-05-12)

* [#985](https://github.com/knurling-rs/defmt/pull/985) Add `--set-addr` option to actively set the `_SEGGER_RTT` address
* [#952](https://github.com/knurling-rs/defmt/pull/952) Support sending dtr on connection for serial port input
* [#965](https://github.com/knurling-rs/defmt/pull/965) Also support `--log-format=online` or  `--log-format=default`
* [#986](https://github.com/knurling-rs/defmt/pull/986) Bump MSRV to 1.81
* [#1028](https://github.com/knurling-rs/defmt/pull/1028) Bump MSRV to 1.83
* [#940](https://github.com/knurling-rs/defmt/pull/940) Allow reading from a serial port

### [defmt-print-v1.0.0] (2025-04-01)

* [#909](https://github.com/knurling-rs/defmt/pull/909) First 1.0 stable release :tada:

### [defmt-print-v0.3.13] (2024-11-27)

* [#807](https://github.com/knurling-rs/defmt/pull/807) Add `watch_elf` flag to allow ELF file reload without restarting `defmt-print`
* [#855](https://github.com/knurling-rs/defmt/pull/855) `defmt-print`: Now uses tokio to make tcp and stdin reads async (in preparation for a `watch elf` flag)

### [defmt-print-v0.3.12] (2024-05-13)

### [defmt-print-v0.3.11] (2024-03-05)

### [defmt-print-v0.3.10] (2023-10-04)

### [defmt-print-v0.3.9] (2023-08-01)

### [defmt-print-v0.3.8] (2023-08-01)

### [defmt-print-v0.3.7] (2023-05-05)

* [#750](https://github.com/knurling-rs/defmt/pull/750) Add support for decoding wire format version 3

### [defmt-print-v0.3.6] (2023-04-05)

### [defmt-print-v0.3.5] (2023-03-29)

### [defmt-print-v0.3.4] (2023-01-24)

* [#719](https://github.com/knurling-rs/defmt/pull/719) `defmt-print`: Fix panic

### [defmt-print-v0.3.3] (2022-10-07)

* [#703](https://github.com/knurling-rs/defmt/pull/703) `defmt-print`: Update to `clap 4.0`.
* [#682](https://github.com/knurling-rs/defmt/pull/682) `defmt-print`: exit when stdin is closed

### [defmt-print-v0.3.2] (2022-03-10)

### [defmt-print-v0.3.0] (2021-11-10)

### [defmt-print-v0.2.2] (2021-06-21)

### [defmt-print-v0.2.1] (2021-05-21)

### [defmt-print-v0.2.0] (2021-02-19)

### [defmt-print-v0.1.0]  (2021-01-15)

Initial release

## defmt-decoder

> Decodes defmt log frames

[defmt-decoder-next]: https://github.com/knurling-rs/defmt/compare/defmt-decoder-v1.3.0...main
[defmt-decoder-v1.3.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v1.3.0
[defmt-decoder-v1.2.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v1.2.0
[defmt-decoder-v1.1.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v1.1.0
[defmt-decoder-v1.0.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v1.0.0
[defmt-decoder-v0.4.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.4.0
[defmt-decoder-v0.3.11]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.3.11
[defmt-decoder-v0.3.10]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.3.10
[defmt-decoder-v0.3.9]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.3.9
[defmt-decoder-v0.3.8]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.3.8
[defmt-decoder-v0.3.7]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.3.7
[defmt-decoder-v0.3.6]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.3.6
[defmt-decoder-v0.3.5]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.3.5
[defmt-decoder-v0.3.4]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.3.4
[defmt-decoder-v0.3.3]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.3.3
[defmt-decoder-v0.3.2]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.3.2
[defmt-decoder-v0.3.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.3.1
[defmt-decoder-v0.3.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.3.0
[defmt-decoder-v0.2.2]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.2.2
[defmt-decoder-v0.2.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.2.1
[defmt-decoder-v0.2.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.2.0
[defmt-decoder-v0.1.4]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.1.4
[defmt-decoder-v0.1.3]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.1.3
[defmt-decoder-v0.1.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-decoder-v0.1.0

### [defmt-decoder-next]

* [#1130](https://github.com/knurling-rs/defmt/pull/1130) Bound the nesting depth of a frame

### [defmt-decoder-v1.3.0] (2026-12-07)

* [#1120](https://github.com/knurling-rs/defmt/pull/1120) Don't preallocate a format slice from its wire length
* [#1066](https://github.com/knurling-rs/defmt/pull/1066) Add support for biased, wrapped index decoding

### [defmt-decoder-v1.2.0] (2026-10-15)

* [#1073](https://github.com/knurling-rs/defmt/pull/1073) Gather symbols from unmerged `.defmt.*` sections

### [defmt-decoder-v1.1.0] (2026-01-20)

* [#1004](https://github.com/knurling-rs/defmt/pull/1004) decoder: add `Send + Sync` bound to returned `StreamDecoder`
* [#990](https://github.com/knurling-rs/defmt/pull/990) improve version mismatch error message, don't mention probe-run.
* [#986](https://github.com/knurling-rs/defmt/pull/986) Bump MSRV to 1.81
* [#966](https://github.com/knurling-rs/defmt/pull/966) Add Frame::fragments() and Frame::display_fragments()
* [#958](https://github.com/knurling-rs/defmt/pull/958) Update to object 0.36
* [#1028](https://github.com/knurling-rs/defmt/pull/1028) Bump MSRV to 1.83
* [#1036](https://github.com/knurling-rs/defmt/pull/1036) Impl `serde::{Serialize, Deserialize}` and `Clone` on `Table` and related types

### [defmt-decoder-v1.0.0] (2025-04-01)

* [#909](https://github.com/knurling-rs/defmt/pull/909) First 1.0 stable release :tada:
* [#902](https://github.com/knurling-rs/defmt/pull/902) Minor change to `impl StreamDecoder` for `Raw` and `Rzcobs`, eliding a lifetime specifier to satisfy Clippy 1.83. No observable change.
* [#916](https://github.com/knurling-rs/defmt/pull/916) Support the ":cbor" display hint, adding new dependency `cbor-edn`.

### [defmt-decoder-v0.4.0] (2024-11-27)

### [defmt-decoder-v0.3.11] (2024-05-13)

### [defmt-decoder-v0.3.10] (2024-03-05)

### [defmt-decoder-v0.3.9] (2023-10-04)

### [defmt-decoder-v0.3.8] (2023-08-01)

### [defmt-decoder-v0.3.7] (2023-05-05)

### [defmt-decoder-v0.3.6] (2023-04-05)

### [defmt-decoder-v0.3.5] (2023-03-29)

### [defmt-decoder-v0.3.4] (2023-01-24)

* [#726](https://github.com/knurling-rs/defmt/pull/726) Remove difference in favor of dissimilar
* [#725](https://github.com/knurling-rs/defmt/pull/725) Replace chrono with time

### [defmt-decoder-v0.3.3] (2022-08-09)

* [#681](https://github.com/knurling-rs/defmt/pull/681) Make use of i/o locking being static since rust `1.61`.

### [defmt-decoder-v0.3.2] (2022-03-10)

### [defmt-decoder-v0.3.1] (2021-11-26)

### [defmt-decoder-v0.3.0] (2021-11-10)

### [defmt-decoder-v0.2.2] (2021-06-21)

### [defmt-decoder-v0.2.1] (2021-05-21)

### [defmt-decoder-v0.2.0] (2021-02-19)

### [defmt-decoder-v0.1.4] (2020-11-26)

### [defmt-decoder-v0.1.3] (2020-11-30)

### [defmt-decoder-v0.1.0] (2020-11-30)

Initial release

## defmt-parser

> Parsing library for defmt format strings

[defmt-parser-next]: https://github.com/knurling-rs/defmt/compare/defmt-parser-v1.1.0...main
[defmt-parser-v1.1.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-parser-v1.1.0
[defmt-parser-v1.0.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-parser-v1.0.0
[defmt-parser-v0.4.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-parser-v0.4.1
[defmt-parser-v0.4.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-parser-v0.4.0
[defmt-parser-v0.3.4]: https://github.com/knurling-rs/defmt/releases/tag/defmt-parser-v0.3.4
[defmt-parser-v0.3.3]: https://github.com/knurling-rs/defmt/releases/tag/defmt-parser-v0.3.3
[defmt-parser-v0.3.2]: https://github.com/knurling-rs/defmt/releases/tag/defmt-parser-v0.3.2
[defmt-parser-v0.3.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-parser-v0.3.1
[defmt-parser-v0.3.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-parser-v0.3.0
[defmt-parser-v0.2.2]: https://github.com/knurling-rs/defmt/releases/tag/defmt-parser-v0.2.2
[defmt-parser-v0.2.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-parser-v0.2.1
[defmt-parser-v0.2.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-parser-v0.2.0
[defmt-parser-v0.1.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-parser-v0.1.0

### [defmt-parser-next]

### [defmt-parser-v1.1.0] (2026-10-15)

* [#1083](https://github.com/knurling-rs/defmt/pull/1083) A bitfield spec whose leading number is not followed by a complete `..end`, such as `{=8}` or `{=0.}`, now returns `Err(InvalidTypeSpecifier)` instead of panicking.
* [#1084](https://github.com/knurling-rs/defmt/pull/1084) Add `parse_with_warnings`, which reports the format strings that a future release will reject. A stray `}` in a literal that a later stray `}` cancels out, such as `}{{}`, is one: `format!` rejects it, so it warns with `Warning::UnmatchedCloseBracket` while still parsing as before.
* [#956](https://github.com/knurling-rs/defmt/pull/956) Link `LICENSE-*` in the crate folder
* [#1028](https://github.com/knurling-rs/defmt/pull/1028) Clarify that MSRV is 1.76
* [#1106](https://github.com/knurling-rs/defmt/pull/1106) Bump the embedded MSRV to Rust 1.81 (Ferrocene 24.11).

### [defmt-parser-v1.0.0] (2025-04-01)

* [#916](https://github.com/knurling-rs/defmt/pull/916) Mark `DisplayHint` as `non_exhaustive`. This is a breaking change.
* [#916](https://github.com/knurling-rs/defmt/pull/916) Add display hint ":cbor", indicating RFC8949 encoded data to be displayed in diagnostic notation.
* [#909](https://github.com/knurling-rs/defmt/pull/909) First 1.0 stable release :tada:

### [defmt-parser-v0.4.1] (2024-11-27)

* [#897](https://github.com/knurling-rs/defmt/pull/897) Added its own README

### [defmt-parser-v0.4.0] (2024-11-27)

### [defmt-parser-v0.3.4] (2024-03-05)

### [defmt-parser-v0.3.3] (2023-05-05)

### [defmt-parser-v0.3.2] (2023-03-29)

### [defmt-parser-v0.3.1] (2022-03-10)

### [defmt-parser-v0.3.0] (2021-11-10)

### [defmt-parser-v0.2.2] (2021-06-21)

### [defmt-parser-v0.2.1] (2021-05-21)

### [defmt-parser-v0.2.0] (2021-02-19)

### [defmt-parser-v0.1.0] (2020-11-30)

Initial release

## defmt-rtt

> Transmit defmt log messages over the RTT (Real-Time Transfer) protocol

[defmt-rtt-next]: https://github.com/knurling-rs/defmt/compare/defmt-rtt-v1.3.2...main
[defmt-rtt-v1.3.2]: https://github.com/knurling-rs/defmt/releases/tag/defmt-rtt-v1.3.2
[defmt-rtt-v1.3.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-rtt-v1.3.1
[defmt-rtt-v1.3.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-rtt-v1.3.0
[defmt-rtt-v1.2.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-rtt-v1.2.0
[defmt-rtt-v1.1.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-rtt-v1.1.0
[defmt-rtt-v1.0.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-rtt-v1.0.0
[defmt-rtt-v0.4.2]: https://github.com/knurling-rs/defmt/releases/tag/defmt-rtt-v0.4.2
[defmt-rtt-v0.4.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-rtt-v0.4.1
[defmt-rtt-v0.4.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-rtt-v0.4.0
[defmt-rtt-v0.3.2]: https://github.com/knurling-rs/defmt/releases/tag/defmt-rtt-v0.3.2
[defmt-rtt-v0.3.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-rtt-v0.3.1
[defmt-rtt-v0.3.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-rtt-v0.3.0
[defmt-rtt-v0.2.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-rtt-v0.2.0
[defmt-rtt-v0.1.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-rtt-v0.1.0

### [defmt-rtt-next]

### [defmt-rtt-v1.3.2] (2026-12-07)

* [#1114](https://github.com/knurling-rs/defmt/pull/1114) Support `drop-on-contention` on targets without compare-and-swap, such as ARMv6-M

### [defmt-rtt-v1.3.1] (2026-10-15)

* [#1108](https://github.com/knurling-rs/defmt/pull/1108) Remove slice bounds panic branch to reduce flash usage.

### [defmt-rtt-v1.3.0] (2026-06-26)

* [#1053](https://github.com/knurling-rs/defmt/pull/1053) Add the `drop-on-contention` feature to trade low interrupt latency for reliable RTT delivery

### [defmt-rtt-v1.2.0] (2026-05-12)

* [#1006](https://github.com/knurling-rs/defmt/pull/1006) Fix `available_buffer_size` ignoring available buffer space when `read < write`
* [#1013](https://github.com/knurling-rs/defmt/pull/1013) Switch to fixed 32-bit types, to support 64-bit targets

### [defmt-rtt-v1.1.0] (2025-10-09)

* [#968](https://github.com/knurling-rs/defmt/pull/968) Add `in_blocking_mode` public method

### [defmt-rtt-v1.0.0] (2025-04-01)

* [#909](https://github.com/knurling-rs/defmt/pull/909) First 1.0 stable release :tada:

### [defmt-rtt-v0.4.2] (2025-03-27)

* [#902](https://github.com/knurling-rs/defmt/pull/902) Use `core::ptr::addr_of_mut!` instead of `&mut` on mutable statics. No observable change.
* [#901](https://github.com/knurling-rs/defmt/pull/901) `defmt-rtt`: Update to critical-section 1.2
* [#915](https://github.com/knurling-rs/defmt/pull/915) Introduced `disable-blocking-mode` feature
* [#949](https://github.com/knurling-rs/defmt/pull/949) Re-worked to remove all usage of `static mut`
* [#950](https://github.com/knurling-rs/defmt/pull/950) Removed some redundant checks from `write` and `flush`

### [defmt-rtt-v0.4.1] (2024-05-13)

### [defmt-rtt-v0.4.0] (2022-10-07)

* [#701](https://github.com/knurling-rs/defmt/pull/701) `defmt-rtt`: Pre-relase cleanup
* [#695](https://github.com/knurling-rs/defmt/pull/695) `defmt-rtt`: Refactor rtt [3/2]
* [#689](https://github.com/knurling-rs/defmt/pull/689) `defmt-rtt`: Update to critical-section 1.0
* [#683](https://github.com/knurling-rs/defmt/pull/683) `defmt-rtt`: Make sure the whole RTT structure is in RAM

### [defmt-rtt-v0.3.2] (2022-03-10)

### [defmt-rtt-v0.3.1] (2021-11-26)

### [defmt-rtt-v0.3.0] (2021-11-26)

### [defmt-rtt-v0.2.0] (2021-02-20)

### [defmt-rtt-v0.1.0] (2020-11-30)

Initial release

## defmt-itm

> Transmit defmt log messages over the ITM (Instrumentation Trace Macrocell) stimulus port

[defmt-itm-next]: https://github.com/knurling-rs/defmt/compare/defmt-itm-v0.4.0...main
[defmt-itm-v0.4.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-itm-v0.4.0
[defmt-itm-v0.3.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-itm-v0.3.0
[defmt-itm-v0.2.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-itm-v0.2.0

### [defmt-itm-next]

* No changes

### [defmt-itm-v0.4.0] (2025-04-01)

* [#909](https://github.com/knurling-rs/defmt/pull/909) Switch to using defmt-1.0
* [#902](https://github.com/knurling-rs/defmt/pull/902) Switch to using critical-section, and copy implementation over from defmt-rtt.

### [defmt-itm-v0.3.0] (2021-11-26)

### [defmt-itm-v0.2.0] (2021-02-20)

Initial release

## defmt-semihosting

> Transmit defmt log messages using semi-hosting breakpoints

[defmt-semihosting-next]: https://github.com/knurling-rs/defmt/compare/defmt-semihosting-v0.4.0...main
[defmt-semihosting-v0.4.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-semihosting-v0.4.0
[defmt-semihosting-v0.3.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-semihosting-v0.3.0
[defmt-semihosting-v0.2.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-semihosting-v0.2.0
[defmt-semihosting-v0.1.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-semihosting-v0.1.0

### [defmt-semihosting-next]

### [defmt-semihosting-v0.4.0] (2026-10-15)

* [#1099](https://github.com/knurling-rs/defmt/pull/1099) Removed `cortex-m` dependency, and `critical-section-single-core` feature

### [defmt-semihosting-v0.3.0] (2025-04-01)

* [#909](https://github.com/knurling-rs/defmt/pull/909) Switch to using defmt-1.0

### [defmt-semihosting-v0.2.0] (2025-03-27)

* [#943](https://github.com/knurling-rs/defmt/pull/943) use critical_section for synchronization.
* [#945](https://github.com/knurling-rs/defmt/pull/945) switch to using semihosting crate and `UnsafeCell`

### [defmt-semihosting-v0.1.0] (2024-11-27)

Initial release

## panic-probe

> Panic handler that exits `probe-run` with an error code

[panic-probe-next]: https://github.com/knurling-rs/defmt/compare/panic-probe-v1.0.0...main
[panic-probe-v1.0.0]: https://github.com/knurling-rs/defmt/releases/tag/panic-probe-v1.0.0
[panic-probe-v0.3.2]: https://github.com/knurling-rs/defmt/releases/tag/panic-probe-v0.3.1
[panic-probe-v0.3.1]: https://github.com/knurling-rs/defmt/releases/tag/panic-probe-v0.3.0
[panic-probe-v0.3.0]: https://github.com/knurling-rs/defmt/releases/tag/panic-probe-v0.2.1
[panic-probe-v0.2.1]: https://github.com/knurling-rs/defmt/releases/tag/panic-probe-v0.2.0
[panic-probe-v0.2.0]: https://github.com/knurling-rs/defmt/releases/tag/panic-probe-v0.1.0
[panic-probe-v0.1.0]: https://github.com/knurling-rs/defmt/releases/tag/panic-probe-v0.0.0

### [panic-probe-next]

* No changes

### [panic-probe-v1.0.0] (2025-04-01)

* [#909](https://github.com/knurling-rs/defmt/pull/909) Switch to using defmt-1.0

### [panic-probe-v0.3.2] (2024-05-13)

### [panic-probe-v0.3.1] (2023-03-29)

### [panic-probe-v0.3.0] (2021-11-26)

### [panic-probe-v0.2.1] (2021-09-17)

### [panic-probe-v0.2.0] (2021-02-20)

### [panic-probe-v0.1.0] (2020-11-30)

### panic-probe-v0.0.0

Initial release

## defmt-test

> A test harness for embedded devices

[defmt-test-next]:  https://github.com/knurling-rs/defmt/compare/defmt-test-v0.5.2...main
[defmt-test-v0.5.2]:  https://github.com/knurling-rs/defmt/releases/tag/defmt-test-v0.5.2
[defmt-test-v0.5.1]:  https://github.com/knurling-rs/defmt/releases/tag/defmt-test-v0.5.1
[defmt-test-v0.5.0]:  https://github.com/knurling-rs/defmt/releases/tag/defmt-test-v0.5.0
[defmt-test-v0.4.0]:  https://github.com/knurling-rs/defmt/releases/tag/defmt-test-v0.4.0
[defmt-test-v0.3.2]:  https://github.com/knurling-rs/defmt/releases/tag/defmt-test-v0.3.2
[defmt-test-v0.3.1]:  https://github.com/knurling-rs/defmt/releases/tag/defmt-test-v0.3.1
[defmt-test-v0.3.0]:  https://github.com/knurling-rs/defmt/releases/tag/defmt-test-v0.3.0
[defmt-test-v0.2.3]:  https://github.com/knurling-rs/defmt/releases/tag/defmt-test-v0.2.3
[defmt-test-v0.2.2]:  https://github.com/knurling-rs/defmt/releases/tag/defmt-test-v0.2.2
[defmt-test-v0.2.1]:  https://github.com/knurling-rs/defmt/releases/tag/defmt-test-v0.2.1
[defmt-test-v0.2.0]:  https://github.com/knurling-rs/defmt/releases/tag/defmt-test-v0.2.0
[defmt-test-v0.1.1]:  https://github.com/knurling-rs/defmt/releases/tag/defmt-test-v0.1.1
[defmt-test-v0.1.0]:  https://github.com/knurling-rs/defmt/releases/tag/defmt-test-v0.1.0

### [defmt-test-next]

### [defmt-test-v0.5.2] (2026-12-07)

* [#1146](https://github.com/knurling-rs/defmt/pull/1146) Update `defmt-test-macros` to 0.3.5.

### [defmt-test-v0.5.1] (2026-10-15)

* [#1102](https://github.com/knurling-rs/defmt/pull/1102) Bump `syn` to v3

### [defmt-test-v0.5.0] (2026-05-12)

* [#1049](https://github.com/knurling-rs/defmt/pull/1049) Pin trybuild to 1.0.89
* [#1046](https://github.com/knurling-rs/defmt/pull/1046) Replace `cortex-m-semihosting` with generic `semihosting` crate to support non-Cortex-M thumb targets

### [defmt-test-v0.4.0] (2025-04-01)

* [#909](https://github.com/knurling-rs/defmt/pull/909) Switch to using defmt-1.0

### [defmt-test-v0.3.2] (2024-03-05)

### [defmt-test-v0.3.1] (2023-10-11)

### [defmt-test-v0.3.0] (2021-11-26)

### [defmt-test-v0.2.3] (2021-05-21)

### [defmt-test-v0.2.2] (2021-04-29)

### [defmt-test-v0.2.1] (2021-02-26)

### [defmt-test-v0.2.0] (2021-02-20)

### [defmt-test-v0.1.1] (2020-12-03)

### [defmt-test-v0.1.0] (2020-11-30)

Initial release

## defmt-test-macros

> Macros for defmt-test

[defmt-test-macros-next]: https://github.com/knurling-rs/defmt/compare/defmt-test-macros-v0.3.5...main
[defmt-test-macros-v0.3.5]: https://github.com/knurling-rs/defmt/releases/tag/defmt-test-macros-v0.3.5
[defmt-test-macros-v0.3.4]: https://github.com/knurling-rs/defmt/releases/tag/defmt-test-macros-v0.3.4
[defmt-test-macros-v0.3.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-test-macros-v0.3.1
[defmt-test-macros-v0.3.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-test-macros-v0.3.0
[defmt-test-macros-v0.2.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-test-macros-v0.2.1
[defmt-test-macros-v0.2.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-test-macros-v0.2.0
[defmt-test-macros-v0.1.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-test-macros-v0.1.1
[defmt-test-macros-v0.1.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-test-macros-v0.1.0

### [defmt-test-macros-next]

### [defmt-test-macros-v0.3.5] (2026-12-07)

* [#1124](https://github.com/knurling-rs/defmt/pull/1124) Don't run `#[ignore]`d tests

### [defmt-test-macros-v0.3.4] (2026-10-15)

* [#1106](https://github.com/knurling-rs/defmt/pull/1106) Bump the embedded MSRV to Rust 1.81 (Ferrocene 24.11).

### [defmt-test-macros-v0.3.1] (2024-03-05)

### [defmt-test-macros-v0.3.0] (2021-11-26)

### [defmt-test-macros-v0.2.1] (2021-05-21)

### [defmt-test-macros-v0.2.0] (2021-02-26)

### [defmt-test-macros-v0.1.1] (2020-11-30)

### [defmt-test-macros-v0.1.0] (2020-11-30)

Initial release

## defmt-json-schema

> JSON schema for defmt

[defmt-json-schema-next]: https://github.com/knurling-rs/defmt/compare/defmt-json-schema-v0.1.1...main
[defmt-json-schema-v0.1.1]: https://github.com/knurling-rs/defmt/releases/tag/defmt-json-schema-v0.1.1
[defmt-json-schema-v0.1.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-json-schema-v0.1.0

### [defmt-json-schema-next]

### [defmt-json-schema-v0.1.1] (2026-10-15)

* [#986](https://github.com/knurling-rs/defmt/pull/986) Bump MSRV to 1.78
* [#1028](https://github.com/knurling-rs/defmt/pull/1028) Bump host MSRV to Rust 1.83

### [defmt-json-schema-v0.1.0] (2022-03-10)

Initial release

## qemu-run

> Runs [`qemu-system-arm`] but decodes [`defmt`] data sent to semihosting

[qemu-run-next]: https://github.com/knurling-rs/defmt/compare/qemu-run-v0.3.2...main
[qemu-run-v0.3.2]: https://github.com/knurling-rs/defmt/releases/tag/qemu-run-v0.3.2
[qemu-run-v0.3.1]: https://github.com/knurling-rs/defmt/releases/tag/qemu-run-v0.3.1
[qemu-run-v0.3.0]: https://github.com/knurling-rs/defmt/releases/tag/qemu-run-v0.3.0
[qemu-run-v0.1.0]: https://github.com/knurling-rs/defmt/releases/tag/qemu-run-v0.1.0

### [qemu-run-next]

### [qemu-run-v0.3.2] (2026-12-07)

* [#1035](https://github.com/knurling-rs/defmt/pull/1035) Specifying the `--verbose` / `-v` option now also prints the actual QEMU command being run.

### [qemu-run-v0.3.1] (2026-10-15)

* [#1073](https://github.com/knurling-rs/defmt/pull/1073) Gather symbols from unmerged `.defmt.*` sections

### [qemu-run-v0.3.0] (2026-05-12)

* [#1048](https://github.com/knurling-rs/defmt/pull/1048) Fixed UART read timeout issue ([#1047](https://github.com/knurling-rs/defmt/pull/1047))
* [#1055](https://github.com/knurling-rs/defmt/pull/1055) Support `--arg foo=bar` to pass `-foo bar` to QEMU
* [#1028](https://github.com/knurling-rs/defmt/pull/1028) Bump MSRV to 1.83
* [#1028](https://github.com/knurling-rs/defmt/pull/1028) Use latest `defmt-decoder` (moves location of `(HOST)` in log messages to end of line)

### [qemu-run-v0.1.0]

Initial release

## defmt-elf2table

> Reads ELF metadata and builds a defmt interner table

Now defunct - lives in [defmt-decoder](#defmt-decoder)

[defmt-elf2table-v0.1.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-elf2table-v0.1.0

### [defmt-elf2table-v0.1.0] (2020-11-30)

Initial release

## defmt-logger

Now defunct - lives in [defmt-decoder](#defmt-decoder)

[defmt-logger-v0.1.0]: https://github.com/knurling-rs/defmt/releases/tag/defmt-logger-v0.1.0

### [defmt-logger-v0.1.0] (2021-01-15)

Initial release
