use core::f64;
use std::{ffi::OsStr, fs, time::{Instant, Duration}};

use nano_lua::{lexing::Lexer, parsing::{parse_top_block, NopVisitor}};
use walkdir::WalkDir;

fn main() {
    let lua_extension = OsStr::new("lua");
    let walker = WalkDir::new("/home/loti/lua_files/")
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension() == Some(lua_extension));

    let mut total_lines: usize = 0;
    let mut total_bytes: usize = 0;
    let mut total_lexemes: usize = 0;
    let mut total_duration = Duration::from_nanos(0);

    let visitor = NopVisitor::new();

    for entry in walker {
        let contents = fs::read_to_string(entry.path()).unwrap();

        let lexer = Lexer::from(&contents);
        let mut lexeme_count: usize = 0;
        let now = Instant::now();
        if true {
            for lexeme in lexer {
                match lexeme {
                    Ok(_) => lexeme_count += 1,
                    Err(e) =>  {
                        println!("{} in {}", e, entry.path().display());
                        break;
                    }
                }
            }
        } else {
            match parse_top_block(&mut lexer.peekable(), &visitor) {
                Ok(_) => (),
                Err(e) => println!("{} in {}", e, entry.path().display()),
            }
        }

        total_duration += now.elapsed();

        total_lines += contents.lines().count();
        total_bytes += contents.as_bytes().len();
        total_lexemes += lexeme_count;
        // println!("{}\t\t{}", lexeme_count, entry.path().display());
    }

    println!("lines: {}, lexemes: {}, MB: {}, us:{}", total_lines, total_lexemes, total_bytes as f64 / 1_000_000 as f64, total_duration.as_micros());
}
