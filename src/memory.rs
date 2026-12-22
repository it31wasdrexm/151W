//! Возврат свободной памяти системе.
//!
//! glibc оставляет освобождённую память у процесса на будущее. Здесь мы просим
//! держать её меньше, а после больших дел — отдать сразу.

#[cfg(all(target_os = "linux", target_env = "gnu"))]
mod glibc {
    use std::ffi::c_int;

    /// Номера параметров из `malloc.h`.
    pub const M_TRIM_THRESHOLD: c_int = -1;
    pub const M_MMAP_THRESHOLD: c_int = -3;
    pub const M_ARENA_MAX: c_int = -8;

    unsafe extern "C" {
        pub fn malloc_trim(pad: usize) -> c_int;
        pub fn mallopt(parameter: c_int, value: c_int) -> c_int;
    }
}

/// Вызывать в самом начале, пока нет других потоков.
pub fn limit() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        /// Большие куски (снимок окна, картинки) берутся у системы отдельно и сразу
        /// возвращаются. Без этого glibc сам поднимает порог, и они остаются в куче.
        const LARGE_BYTES: i32 = 128 * 1024;
        /// По умолчанию у каждого потока своя куча, до восьми на ядро.
        const ARENAS: i32 = 2;
        // SAFETY: mallopt только меняет настройки. Неизвестные он пропускает.
        unsafe {
            glibc::mallopt(glibc::M_MMAP_THRESHOLD, LARGE_BYTES);
            glibc::mallopt(glibc::M_TRIM_THRESHOLD, LARGE_BYTES);
            glibc::mallopt(glibc::M_ARENA_MAX, ARENAS);
        }
    }
}

pub fn give_back() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: malloc_trim ничего не освобождает сам, только отдаёт системе пустые страницы.
    unsafe {
        glibc::malloc_trim(0);
    }
}
