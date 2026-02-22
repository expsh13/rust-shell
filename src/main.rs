use std::{
    io::{Write, stdin, stdout},
    process::Command,
};

fn main() {
    loop {
        print!("> ");
        stdout().flush();

        let mut input = String::new();
        stdin().read_line(&mut input).unwrap();

        let mut ports = input.trim().split_whitespace();
        let command = ports.next().unwrap();
        let args = ports;

        let mut child = Command::new(command).args(args).spawn().unwrap();

        child.wait();
    }
}
