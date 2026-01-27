#[macro_export]
macro_rules! debug_log {
    ($($arg:tt)*) => {
        $crate::common::log(&format!($($arg)*))
    }
}

#[macro_export]
macro_rules! unreachable_bug {
    () => {
        unreachable!("Unreachable code reached. This is a compiler bug")
    };
}
