#[inline(always)]
pub fn sbi_call(which: usize, fid: usize, arg0: usize, arg1: usize) -> usize {
    let mut ret;
    unsafe {
        core::arch::asm!(
            "ecall",
            inlateout("x10") arg0 => ret,
            in("x11") arg1,
            in("x16") fid,
            in("x17") which,
        );
    }
    ret
}

const SBI_CONSOLE_PUTCHAR: usize = 1;

/// use sbi call to putchar in console (qemu uart handler)
pub fn console_putchar(c: usize) {
    sbi_call(SBI_CONSOLE_PUTCHAR, 0, c, 0);
}

const SBI_SRST: usize = 0x53525354;
const SBI_SRST_FID: usize = 0; // sbi_system_reset
const RESET_TYPE_SHUTDOWN: usize = 0;
const RESET_REASON_NONE: usize = 0;

pub fn shutdown() -> ! {
    sbi_call(
        SBI_SRST,
        SBI_SRST_FID,
        RESET_TYPE_SHUTDOWN,
        RESET_REASON_NONE,
    );
    panic!("It should shutdown!");
}
