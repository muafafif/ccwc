use clap::Parser;
use std::io::{self, Read};

#[derive(Parser)]
#[command(name = "ccwc", about = "Count lines, words, and bytes", long_about = None)]
struct Args {
    #[arg(short = 'l', long = "lines")]
    lines: bool,
    #[arg(short = 'w', long = "words")]
    words: bool,
    #[arg(short = 'c', long = "bytes")]
    bytes: bool,
    
    file: Option<String>,

}


fn count(buf: Vec<u8>) -> (u64, u64, u64) {
    let mut lines = 0;
    let mut words = 0;
    let mut bytes = 0;

    let mut in_word = false;
    for c in buf {
        bytes += 1;
        if c == b'\n' {     
            lines += 1;
        }

        if c.is_ascii_whitespace() {
            if in_word {
                words += 1;
            }
            in_word = false;
        } else {
            in_word = true;
        }
    }
    if in_word {
        words += 1;
    }

    (lines, words, bytes)
}


fn main() {
    let args = Args::parse();
    let mut buf = Vec::new();
    if let Some(file) = &args.file {
        let mut file = std::fs::File::open(file).unwrap();
        file.read_to_end(&mut buf).unwrap();
    } else {
        io::stdin().read_to_end(&mut buf).unwrap();
    }

    let (lines, words, bytes) = count(buf);
    let mut result = String::new();
    
    if !args.lines && !args.words && !args.bytes {
        result.push_str(&format!("{} {} {}", lines, words, bytes));
    }

    if args.lines {
        result.push_str(&format!("{} ", lines));
    }

    if args.words {
        result.push_str(&format!("{} ", words));
    }

    if args.bytes {
        result.push_str(&format!("{} ", bytes));
    }

    if result.ends_with(" ") {
        result.pop();
    }   

    if let Some(file) = &args.file {
        result.push_str(&format!(" {}", file));
    }
    
    println!("{}", result);
}


#[cfg(test)]
mod test {
    use assert_cmd::Command;
    use super::*;
    #[test]
    fn test_count_single_word() {
        let s = b"Hello".to_vec();
        assert_eq!(count(s), (0, 1, 5));
    }

    #[test]
    fn test_count_single_line_multiple_words() {
        let s = b"Hello world".to_vec();
        assert_eq!(count(s), (0, 2, 11));
    }

    #[test]
    fn test_count_multiple_lines() {
        let s = b"Hello\nworld".to_vec();
        assert_eq!(count(s), (1, 2, 11));
    }

    #[test]
    fn test_count_multiple_lines_multiple_words() {
        let s = b"Hello world\nthis is a test".to_vec();
        assert_eq!(count(s), (1, 6, 26));
    }

    #[test]
    fn test_trailing_new_line() {
        let s = b"Hello\nworld\n".to_vec();
        assert_eq!(count(s), (2, 2, 12));
    }

    #[test]
    fn test_lines_only() {
        let s = b"\n\n\n".to_vec();
        assert_eq!(count(s), (3, 0, 3));
    }

    #[test]
    fn test_words_only() {
        let s = b"Hello world this is a test".to_vec();
        assert_eq!(count(s), (0, 6, 26));
    }

    #[test]
    fn test_bytes_only() {
        let s = b"Helloworldthisisatest".to_vec();
        assert_eq!(count(s), (0, 1, 21));
    }

    #[test]
    fn test_multiple_spaces() {
        let s = b"Hello     world".to_vec();
        assert_eq!(count(s), (0, 2, 15));
    }

    #[test]
    fn test_tabs() {
        let s = b"Hello\tworld".to_vec();
        assert_eq!(count(s), (0, 2, 11));
    }

    #[test]
    fn test_count_empty_string() {
        let s = b"".to_vec();
        assert_eq!(count(s), (0, 0, 0));
    }

}
    