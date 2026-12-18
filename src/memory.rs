//! Возврат свободной памяти системе.
//!
//! glibc оставляет освобождённую память у процесса на будущее. Когда окно закрыто,
//! она больше не нужна: просим отдать её системе.

pub fn give_back() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: malloc_trim ничего не освобождает сам, только отдаёт системе пустые страницы.
    unsafe {
        malloc_trim(0);
    }
}

#[cfg(all(target_os = "linux", target_env = "gnu"))]
unsafe extern "C" {
    fn malloc_trim(pad: usize) -> i32;
}
