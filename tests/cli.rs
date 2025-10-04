use assert_cmd::Command;

#[test]
fn test_cli_count_success() {
    let mut cmd = Command::cargo_bin("ccwc").unwrap();
    cmd.arg("test.txt").assert().success();
}

#[test]
fn test_cli_count_all_with_file() {
    let mut cmd = Command::cargo_bin("ccwc").unwrap();
    cmd.arg("test.txt")
       .assert()
       .success()
       .stdout("8850 58164 336747 test.txt\n");
}

#[test]
fn test_cli_count_lines_with_file() {
    let mut cmd = Command::cargo_bin("ccwc").unwrap();
    cmd.arg("-l").arg("test.txt")
       .assert()
       .success()
       .stdout("8850 test.txt\n");
}

#[test]
fn test_cli_count_words_with_file() {
    let mut cmd = Command::cargo_bin("ccwc").unwrap();
    cmd.arg("-w").arg("test.txt")
       .assert()
       .success()
       .stdout("58164 test.txt\n");
}

#[test]
fn test_cli_count_bytes_with_file() {
    let mut cmd = Command::cargo_bin("ccwc").unwrap();
    cmd.arg("-c").arg("test.txt")
       .assert()
       .success()
       .stdout("336747 test.txt\n");
}

#[test]
fn test_cli_count_all_with_stdin() {
    let mut cmd = Command::cargo_bin("ccwc").unwrap();
    let input = "hello world\nthis is a test\n";

    cmd.write_stdin(input)
       .assert()
       .success()
       .stdout("2 6 27\n");
}

#[test]
fn test_cli_count_lines_with_stdin() {
    let mut cmd = Command::cargo_bin("ccwc").unwrap();
    let input = "hello world\nthis is a test\n";

    cmd.write_stdin(input)
       .arg("-l")
       .assert()
       .success()
       .stdout("2\n");
}

#[test]
fn test_cli_count_words_with_stdin() {
    let mut cmd = Command::cargo_bin("ccwc").unwrap();
    let input = "hello world\nthis is a test\n";

    cmd.write_stdin(input)
       .arg("-w")
       .assert()
       .success()
       .stdout("6\n");
}

#[test]
fn test_cli_count_bytes_with_stdin() {
    let mut cmd = Command::cargo_bin("ccwc").unwrap();
    let input = "hello world\nthis is a test\n";

    cmd.write_stdin(input)
       .arg("-c")
       .assert()
       .success()
       .stdout("27\n");
}
