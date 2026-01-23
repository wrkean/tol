#[macro_export]
macro_rules! debug_log {
    ($($arg:tt)*) => {
        $crate::common::log(&format!($($arg)*))
    }
}
