use decision_check::Table;
use std::{env, process::ExitCode};

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let Some(mask) = args.next() else {
        return usage();
    };
    let Some(source) = args.next() else {
        return usage();
    };
    if args.next().is_some() {
        return usage();
    }
    let Some(mask) = mask
        .to_str()
        .filter(|s| s.len() == 8 && s.bytes().all(|c| c.is_ascii_hexdigit()))
        .and_then(|s| u32::from_str_radix(s, 16).ok())
    else {
        return usage();
    };
    let Some(text) = source.to_str() else {
        return usage();
    };
    let actual = match Table::rule(text) {
        Ok(value) => value,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let mut different = 0;
    for failed in Table::from_mask(mask).differences(actual) {
        different += 1;
        println!(
            "a b c d e = {:?}, expected {}, observed {}",
            failed.flags.map(u8::from),
            u8::from(failed.expected),
            u8::from(failed.actual)
        );
    }
    println!(
        "{} of 32 rows match. Observed mask {:08x}.",
        32 - different,
        actual.mask()
    );
    if different == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn usage() -> ExitCode {
    eprintln!(
        "No comparison ran. Supply the reference mask as eight hexadecimal digits and one quoted rule, for example decision-check 88888888 'a & b'."
    );
    ExitCode::from(2)
}
