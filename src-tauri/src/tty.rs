//! 기존 방식에서는 Claude Code가 멈춘 동안 터미널이 받은 키와 스크롤을 화면에 그대로 찍는다.
//! 창이 떠 있는 동안 그것을 막고, 닫을 때 쌓인 입력을 버린다.
use std::fs::File;
use std::os::fd::AsRawFd;
use std::sync::OnceLock;

static SAVED: OnceLock<(File, libc::termios)> = OnceLock::new();

pub fn quiet() {
    let Ok(tty) = File::options().read(true).write(true).open("/dev/tty") else { return };
    unsafe {
        // Claude가 뒤에서 실행한 git commit 등에서 불렸다면 터미널은 우리 것이 아니다.
        if libc::tcgetpgrp(tty.as_raw_fd()) != libc::getpgrp() {
            return;
        }
        let mut mode: libc::termios = std::mem::zeroed();
        if libc::tcgetattr(tty.as_raw_fd(), &mut mode) != 0 {
            return;
        }
        let saved = mode;
        // ISIG도 꺼서 터미널에서 누른 Ctrl+C에 쓰던 글이 사라지지 않게 한다.
        mode.c_lflag &= !(libc::ECHO | libc::ISIG);
        mode.c_iflag &= !libc::IMAXBEL;
        libc::tcsetattr(tty.as_raw_fd(), libc::TCSANOW, &mode);
        let _ = SAVED.set((tty, saved));
    }
}

pub fn restore() {
    if let Some((tty, saved)) = SAVED.get() {
        unsafe {
            libc::tcflush(tty.as_raw_fd(), libc::TCIFLUSH);
            libc::tcsetattr(tty.as_raw_fd(), libc::TCSANOW, saved);
        }
    }
}
