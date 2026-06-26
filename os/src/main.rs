#![no_std]
#![no_main]

use log::*;
#[macro_use]
mod console;
pub mod batch;
pub mod lang_items;
pub mod logging;
pub mod sbi;
pub mod sync;
pub mod syscall;
pub mod trap;

use crate::sbi::shutdown;

core::arch::global_asm!(include_str!("entry.asm"));
core::arch::global_asm!(include_str!("link_app.S"));

fn clear_bss() {
    unsafe extern "C" {
        fn sbss();
        fn ebss();
    }

    (sbss as usize..ebss as usize).for_each(|a| unsafe { (a as *mut u8).write_volatile(0) });
}

#[unsafe(no_mangle)]
pub fn rust_main() -> ! {
    clear_bss();
    logging::init();
    info!("Hello World!");
    shutdown();
}

// const SYSCALL_EXIT: usize = 93;

// pub fn sys_exit(xstate: i32) -> isize {
//     syscall(SYSCALL_EXIT, [xstate as usize, 0, 0])
// }
