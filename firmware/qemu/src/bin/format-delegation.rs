#![no_std]
#![no_main]

use cortex_m as _;
use cortex_m_rt::entry;
use semihosting::process::ExitCode;

use defmt::{Format, Formatter};
use defmt_semihosting as _; // global logger

#[derive(Format)]
struct Number(u16);

struct DelegatingStruct {
    n: Number,
}

// Manual `Format` implementation that delegates to the derived `Format`
// implementation of a field, as in issue #1002.
impl Format for DelegatingStruct {
    fn format(&self, fmt: Formatter) {
        self.n.format(fmt);
    }
}

#[entry]
fn main() -> ! {
    defmt::info!("hello");

    let instance = DelegatingStruct { n: Number(42) };
    defmt::info!("{:?}", instance);

    defmt::info!("end");

    ExitCode::SUCCESS.exit_process()
}

// like `panic-semihosting` but doesn't print to stdout (that would corrupt the defmt stream)
#[cfg(target_os = "none")]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    ExitCode::FAILURE.exit_process()
}
