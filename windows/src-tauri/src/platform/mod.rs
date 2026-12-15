//! Отличия систем. Остальной код вызывает только то, что объявлено здесь.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryMode {
    Normal,
    /// Движок сбрасывает кэши и ужимает страницу. Музыка продолжает играть.
    Low,
}

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use windows::set_memory_mode;

// Заглушка для проверки кода на Linux, см. linux.rs.
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::set_memory_mode;
