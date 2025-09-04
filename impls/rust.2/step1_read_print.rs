mod printer;
mod reader;
mod types;

use crate::reader::Reader;
use color_eyre::Result as EyreResult;
use std::io::{Stdin, StdoutLock, Write};
use crate::printer::print_str;
use crate::types::MalDataType;

fn main() -> EyreResult<()> {
    let (mut stdin, mut stdout) = setup()?;
    loop {
        rep(&mut stdin, &mut stdout)?;
    }
}

fn setup() -> EyreResult<(Stdin, StdoutLock<'static>)> {
    color_eyre::install()?;
    let stdout = std::io::stdout().lock();
    let stdin = std::io::stdin();
    Ok((stdin, stdout))
}

fn read(stdin: &mut Stdin, stdout: &mut StdoutLock) -> EyreResult<Vec<MalDataType>> {
    stdout.write_all(b"user> ")?;
    stdout.flush()?;
    let mut buf = String::new();
    stdin.read_line(&mut buf)?;
    Ok(Reader::read_str(&buf)?)
}

fn eval(input: Vec<MalDataType>) -> Vec<MalDataType> {
    input
}

fn print(data: Vec<MalDataType>, stdout: &mut StdoutLock) -> EyreResult<()> {
    let mut output = String::new();
    let mut first = true;
    for item in data {
        if first {
            first = false;
        } else {
            output += " ";
        }
        output += print_str(&item).as_str();
    }
    output += "\n";
    stdout.write_all(&output.into_bytes())?;
    stdout.flush()?;
    Ok(())
}

fn rep(stdin: &mut Stdin, stdout: &mut StdoutLock) -> EyreResult<()> {
    print(
        eval(
        read(stdin, stdout)?
        ), stdout
    )?;
    Ok(())
}
