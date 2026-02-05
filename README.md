# Coding Challenge: wc

This is a practice for the `wc` command in Rust. This challenge is inspired by [CodingChallenges.fyi](https://codingchallenges.fyi/challenges/challenge-wc/).


## Usage 

### Using file

```bash
$ cargo run -- test.txt
```

### Using stdin

```bash
$ cargo run 
```

### Using printf/echo

```bash
$ printf "hello world\nthis is a test\n" | cargo run

$ echo "hello world\nthis is a test\n" | cargo run
```

### Using tags

```bash
# Show lines only
$ cargo run -- --l test.txt

# Show words only
$ cargo run -- --w test.txt

# Show bytes only
$ cargo run -- --c test.txt
```


