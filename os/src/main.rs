#![no_std]
#![no_main]

use log::info;

mod console;
mod lang_items;
mod logging;
mod sbi;
mod syscall;

use crate::sbi::shutdown;

core::arch::global_asm!(include_str!("entry.asm"));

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
