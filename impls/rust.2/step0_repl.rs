use std::io::{Stdin, StdoutLock, Write};
use color_eyre::Result;

fn main() -> Result<()> {
    let (mut stdin, mut stdout) = setup();
    loop {
        rep(&mut stdin, &mut stdout)?;
    }
}

fn setup() -> (Stdin, StdoutLock<'static>) {
    let stdout = std::io::stdout().lock();
    let stdin = std::io::stdin();
    (stdin, stdout)
}

fn read(stdin: &mut Stdin, stdout: &mut StdoutLock) -> Result<String> {
    stdout.write_all(b"user> ")?;
    stdout.flush()?;

    let mut buf = String::new();
    stdin.read_line(&mut buf)?;
    Ok(buf)
}

fn eval(input: &str) -> String {
    input.to_string()
}

fn print(input: &str, stdout: &mut StdoutLock) -> Result<()> {
    stdout.write_all((input.to_string() + "\n").as_bytes())?;
    stdout.flush()?;
    Ok(())
}

fn rep(stdin: &mut Stdin, stdout: &mut StdoutLock) -> Result<()> {
    print(eval(read(stdin, stdout)?.as_str()).as_str(), stdout)?;
    Ok(())
}