use core::f64;
use std::{
    ffi::OsStr,
    fs,
    time::{Duration, Instant},
};

use nano_lua::{
    lexing::{Lexer, LexingError},
    parsing::{parse_top_block, Error, NopVisitor},
};
use phf::phf_set;
use walkdir::WalkDir;

static KNOWN_INVALID: phf::Set<&'static str> = phf_set! {
    // Python code??
    "/home/loti/lua_files/luacheck/spec/samples/python_code.lua",
    // File was created to throw syntatx error
    "/home/loti/lua_files/kong/spec/fixtures/invalid-module.lua",
};

fn main() {
    let lua_extension = OsStr::new("lua");
    let walker = WalkDir::new("/home/loti/lua_files/")
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension() == Some(lua_extension))
        .filter(|e| !KNOWN_INVALID.contains(e.path().to_str().unwrap()));

    let mut total_lines: usize = 0;
    let mut total_bytes: usize = 0;
    let mut total_lexemes: usize = 0;
    let mut total_duration = Duration::from_nanos(0);

    let mut visitor = NopVisitor::new();
    let now_whole = Instant::now();

    for entry in walker {
        let contents = match fs::read_to_string(entry.path()) {
            Ok(c) => c,
            Err(_) => continue,
        };

        if contents.starts_with("#!") {
            continue;
        }

        let lexer = Lexer::from(&contents);
        let mut lexeme_count: usize = 0;
        let line_count = contents.lines().count();
        let byte_count = contents.as_bytes().len();

        let now_eval = Instant::now();
        if false {
            for lexeme in lexer {
                match lexeme {
                    Ok(_) => lexeme_count += 1,
                    Err(e) => {
                        println!("{} in {}", e, entry.path().display());
                        break;
                    }
                }
            }
            total_duration += now_eval.elapsed();
            total_lines += line_count;
            total_bytes += byte_count;
            total_lexemes += lexeme_count;
        } else {
            let result = parse_top_block(&mut lexer.peekable(), &mut visitor);
            match result {
                Ok(_) => {
                    total_duration += now_eval.elapsed();
                    total_lines += line_count;
                    total_bytes += byte_count;
                    total_lexemes += lexeme_count;
                }
                Err(e) => match e {
                    Error::LexingError(LexingError::NotSupported {
                        message: _,
                        line: _,
                        pos: _,
                    }) => (),
                    e => println!("{} in {}", e, entry.path().display()),
                },
            }
        }
    }

    let mb = total_bytes as f64 / 1_000_000 as f64;
    let duration_whole = now_whole.elapsed();

    println!("duration whole ms: {}", duration_whole.as_millis());
    println!(
        "lines: {}, lexemes: {}, MB: {}, us:{}",
        total_lines,
        total_lexemes,
        mb,
        total_duration.as_micros()
    );

    let print_perf = |s: f64, msg: &str| {
        println!(
            "{}: lines: {}, lexemes: {}, MB: {}",
            msg,
            total_lines as f64 / s,
            total_lexemes as f64 / s,
            mb / s,
        );
    };

    print_perf(total_duration.as_secs_f64(), "Per second eval");
    print_perf(duration_whole.as_secs_f64(), "Per second whole");
}
