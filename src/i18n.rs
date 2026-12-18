//! Язык интерфейса: русский или английский.
//!
//! Язык хранится в одном флаге, а не передаётся в каждый вид: тексты нужны и в ошибках,
//! и в трее, куда состояние приложения не доходит.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::storage::settings::Language;

static IS_ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn set(language: Language) {
    IS_ENGLISH.store(language == Language::English, Ordering::Relaxed);
}

pub fn is_english() -> bool {
    IS_ENGLISH.load(Ordering::Relaxed)
}

/// Текст на текущем языке.
pub fn tr(russian: &'static str, english: &'static str) -> &'static str {
    if is_english() { english } else { russian }
}

/// Как `format!`, но с двумя шаблонами: русским и английским.
macro_rules! format_tr {
    ($russian:literal, $english:literal $(, $argument:expr)* $(,)?) => {
        if $crate::i18n::is_english() {
            format!($english $(, $argument)*)
        } else {
            format!($russian $(, $argument)*)
        }
    };
}

pub(crate) use format_tr;
