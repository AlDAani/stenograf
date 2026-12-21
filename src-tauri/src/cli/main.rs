//! `stenograf-cli`: the desktop app's core from a terminal. Models are shared
//! with the app (`<app data>/models`). Progress and errors go to stderr,
//! results and the summary to stdout.

mod args;
mod commands;
mod exports;
mod inputs;
mod meeting;
mod output;
mod progress;
mod transcribe;

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::process::ExitCode;

use args::{ArgError, Command};
use commands::Failure;
use stenograf_lib::core::i18n::Locale;

fn main() -> ExitCode {
    let env = env_logger::Env::default().default_filter_or("warn");
    let _ = env_logger::Builder::from_env(env).try_init();
    // Native model logs stay hidden unless RUST_LOG asks for them.
    transcribe_cpp::init_logging();

    let raw: Vec<OsString> = std::env::args_os().skip(1).collect();
    let (locale, rest) = match args::take_lang(raw) {
        Ok((lang, rest)) => (lang.unwrap_or_else(args::env_locale), rest),
        Err(e) => return usage_error(&e, args::env_locale()),
    };
    let command = match args::parse(rest) {
        Ok(command) => command,
        Err(e) => return usage_error(&e, locale),
    };
    let m = &locale.messages().cli;
    let result = match command {
        Command::Help => {
            print!("{}", m.usage);
            Ok(ExitCode::SUCCESS)
        }
        Command::Version => {
            println!("stenograf-cli {}", env!("CARGO_PKG_VERSION"));
            Ok(ExitCode::SUCCESS)
        }
        Command::Models { models_dir } => commands::models(models_dir, locale),
        Command::Download { id, models_dir } => commands::download(&id, models_dir, locale),
        Command::Transcribe(args) => transcribe::run(args, locale),
        Command::Meeting(args) => meeting::run(args, locale),
    };
    result.unwrap_or_else(|failure| {
        let (text, hint) = match failure {
            Failure::App { error, hint } => (error.localized(locale), hint),
            Failure::Message { text, hint } => (text, hint),
        };
        eprintln!("{}", (m.error)(&text));
        if let Some(hint) = hint {
            eprintln!("{hint}");
        }
        ExitCode::FAILURE
    })
}

fn usage_error(error: &ArgError, locale: Locale) -> ExitCode {
    let m = &locale.messages().cli;
    eprintln!("{}\n\n{}", error.message(&m.args), m.help_hint);
    ExitCode::from(2)
}
