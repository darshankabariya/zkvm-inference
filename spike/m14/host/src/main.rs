//! `m14`: the measurements of milestone M14 in SP1's executor, with gas estimation on.
//!
//! ```text
//! m14 all                                   every measurement of the exit test, one RESULT line each
//! m14 plan                                  the commands `m14 all` runs, one a line
//! m14 program                               size and SHA-256 of the guest program
//! m14 merkle   sha256|poseidon2 DEPTH PATHS
//! m14 sumcheck m61|kb4|gl2 2|3 poseidon2|sha256 ROUNDS
//! m14 inner    m61|kb4|gl2 read|table|product N        a vector of 2^N values against N challenges
//! m14 proof    read|touch|poseidon2-words|poseidon2-bytes|sha256 BYTES
//! ```
//!
//! Each measurement runs the guest twice, without the measured thing and with it, checks what the
//! guest committed against the native computation, and prints one line starting with `RESULT`. A
//! difference prints `MISMATCH` and the command exits with code 1.

use m14_host::{client, measure, plan, program, Cost};

fn print_plan() {
    for cmd in plan() {
        println!("m14 {}", cmd.join(" "));
    }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("plan") => print_plan(),
        Some("program") => {
            let (bytes, sha) = program();
            println!("PROGRAM bytes={bytes} sha256={sha}");
        }
        Some("all") => {
            let (bytes, sha) = program();
            println!("PROGRAM bytes={bytes} sha256={sha}");
            let client = client().await;
            for cmd in plan() {
                println!("$ m14 {}", cmd.join(" "));
                report(measure(&client, &cmd).await);
            }
        }
        Some("help") | None => {
            println!("usage: m14 all | plan | program | merkle ... | sumcheck ... | inner ... | proof ...");
            println!("the commands of the exit test:");
            print_plan();
        }
        Some(_) => {
            let client = client().await;
            report(measure(&client, &args).await);
        }
    }
}

fn report(result: Result<Cost, String>) {
    match result {
        Ok(cost) => println!("{}", cost.line()),
        Err(e) => {
            println!("{e}");
            std::process::exit(1);
        }
    }
}
