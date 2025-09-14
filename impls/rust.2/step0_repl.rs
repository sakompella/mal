use std::io::{Stdin, StdoutLock, Write};
use color_eyre::Result;
use rustyline::{DefaultEditor, Editor};
use rustyline::history::DefaultHistory;

fn main() -> Result<()> {
    color_eyre::install()?;
    let mut rustyline = DefaultEditor::new()?;
    loop {
        rep(&mut rustyline)?;
    }
}

fn setup() -> (Stdin, StdoutLock<'static>) {
    let stdout = std::io::stdout().lock();
    let stdin = std::io::stdin();
    (stdin, stdout)
}

fn read(rustyline: &mut Editor<(), DefaultHistory>) -> Result<String> {
    let line = rustyline.readline("user> ");
    match line {
        Ok(line) => {}
        Err(e) => {}
    }
    stdout.write_all(b"user> ")?;
    stdout.flush()?;

    let mut buf = String::new();
    stdin.read_line(&mut buf)?;
    Ok(buf)
}

fn eval(input: &str) -> String {
    input.to_string()
}

fn print(input: &str, stdout: &mut Editor<(), DefaultHistory>) -> Result<()> {
    stdout.write_all((input.to_string() + "\n").as_bytes())?;
    stdout.flush()?;
    Ok(())
}

fn rep(rustyline: &mut Editor<(), DefaultHistory>) -> Result<()> {
    print(eval(read(rustyline)?.as_str()).as_str(), rustyline)?;
    Ok(())
}