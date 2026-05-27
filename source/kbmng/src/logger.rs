use std::sync::OnceLock;

pub static IN_RUNNER: OnceLock<bool> = OnceLock::new();

#[macro_export]
macro_rules! msgln {
    () => {
        use std::io::Write;

        std::io::stdout().write_all("MSG ::".cyan().as_bytes()).ok();
    };
    ($($arg:tt)*) => {{
        use std::io::Write;
        use owo_colors::OwoColorize;
        use $crate::logger::IN_RUNNER;

        let message = if *IN_RUNNER.get().unwrap_or(&false) {
            format!("MSG :: {}\n", format!($($arg)*))
        } else {
            format!("MSG :: {}\n", format!($($arg)*)).cyan().to_string()
        };

        std::io::stdout().write_all(message.as_bytes()).ok();
    }};
}

#[macro_export]
macro_rules! warnln {
    () => {
        use std::io::Write;

        std::io::stderr().write_all("WRN ::".yellow().as_bytes()).ok();
    };
    ($($arg:tt)*) => {{
        use std::io::Write;
        use owo_colors::OwoColorize;
        use $crate::logger::IN_RUNNER;

        let message = if *IN_RUNNER.get().unwrap_or(&false) {
            format!("WRN :: {}\n", format!($($arg)*))
        } else {
            format!("WRN :: {}\n", format!($($arg)*)).yellow().to_string()
        };

        std::io::stderr().write_all(message.as_bytes()).ok();
    }};
}

#[macro_export]
macro_rules! errorln {
    () => {
        use std::io::Write;

        std::io::stderr().write_all("ERR ::".red().as_bytes()).ok();
    };
    ($($arg:tt)*) => {{
        use std::io::Write;
        use owo_colors::OwoColorize;
        use $crate::logger::IN_RUNNER;

        let message = if *IN_RUNNER.get().unwrap_or(&false) {
            format!("ERR :: {}\n", format!($($arg)*))
        } else {
            format!("ERR :: {}\n", format!($($arg)*)).red().to_string()
        };

        std::io::stderr().write_all(message.as_bytes()).ok();
    }};
}

pub fn initialize() {
    IN_RUNNER
        .set(std::env::var("CI").map(|_| true).unwrap_or(false))
        .unwrap_or_else(|_| {
            panic!("Logger has already been initialized");
        });
}
