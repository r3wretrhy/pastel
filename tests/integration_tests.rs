use assert_cmd::Command;

fn pastel() -> Command {
    let mut cmd = assert_cmd::cargo_bin_cmd!("pastel");
    cmd.env_remove("PASTEL_COLOR_MODE");
    cmd
}

#[test]
fn color_reads_colors_from_args() {
    pastel()
        .arg("color")
        .arg("red")
        .assert()
        .success()
        .stdout("hsl(0,100.0%,50.0%)\n");

    pastel()
        .arg("color")
        .arg("red")
        .arg("blue")
        .assert()
        .success()
        .stdout("hsl(0,100.0%,50.0%)\nhsl(240,100.0%,50.0%)\n");

    pastel().arg("color").arg("no color").assert().failure();
}

#[test]
fn color_reads_colors_from_stdin() {
    pastel()
        .arg("color")
        .write_stdin("red\nblue\n")
        .assert()
        .success()
        .stdout("hsl(0,100.0%,50.0%)\nhsl(240,100.0%,50.0%)\n");

    pastel()
        .arg("color")
        .write_stdin("no color")
        .assert()
        .failure();
}

#[test]
fn format_basic() {
    pastel()
        .arg("format")
        .arg("hex")
        .arg("red")
        .assert()
        .success()
        .stdout("#ff0000\n");

    pastel()
        .arg("format")
        .arg("rgb")
        .arg("red")
        .arg("blue")
        .assert()
        .success()
        .stdout("rgb(255, 0, 0)\nrgb(0, 0, 255)\n");
}

#[test]
fn pipe_into_format_command() {
    let first = pastel()
        .arg("color")
        .arg("red")
        .arg("teal")
        .arg("hotpink")
        .assert()
        .success();

    pastel()
        .arg("format")
        .arg("name")
        .write_stdin(String::from_utf8(first.get_output().stdout.clone()).unwrap())
        .assert()
        .success()
        .stdout("red\nteal\nhotpink\n");
}

#[test]
fn sort_by_basic() {
    pastel()
        .arg("sort-by")
        .arg("luminance")
        .arg("gray")
        .arg("white")
        .arg("black")
        .assert()
        .success()
        .stdout("hsl(0,0.0%,0.0%)\nhsl(0,0.0%,50.2%)\nhsl(0,0.0%,100.0%)\n");
}

#[test]
fn set_basic() {
    pastel()
        .arg("set")
        .arg("hsl-hue")
        .arg("120")
        .arg("red")
        .assert()
        .success()
        .stdout("hsl(120,100.0%,50.0%)\n");

    pastel()
        .arg("set")
        .arg("hsl-saturation")
        .arg("0.1")
        .arg("red")
        .assert()
        .success()
        .stdout("hsl(0,10.0%,50.0%)\n");

    pastel()
        .arg("set")
        .arg("hsl-lightness")
        .arg("0.5")
        .arg("white")
        .assert()
        .success()
        .stdout("hsl(0,0.0%,50.0%)\n");
}

fn stdout_of(cmd: &mut Command) -> String {
    let output = cmd.assert().success().get_output().stdout.clone();
    String::from_utf8(output).unwrap()
}

#[test]
fn explicit_color_mode_stays_machine_readable_when_not_a_terminal() {
    // --color-mode selects ANSI depth for paint/format. It must not switch
    // `color` or `list` to the terminal layout, or pipes stop working.
    pastel()
        .args(["--color-mode", "24bit", "color", "red"])
        .assert()
        .success()
        .stdout("hsl(0,100.0%,50.0%)\n");

    let mut list_cmd = pastel();
    list_cmd.args(["--color-mode", "8bit", "list"]);
    let list = stdout_of(&mut list_cmd);
    assert!(!list.contains('\x1b'));
    assert!(list.lines().any(|line| line == "red"));
}

#[test]
fn force_color_shows_layout_when_stdout_is_not_a_terminal() {
    let mut color_cmd = pastel();
    color_cmd.args(["--force-color", "color", "red"]);
    let color_text = stdout_of(&mut color_cmd);
    assert!(
        color_text.contains('\x1b'),
        "expected ANSI colors in `pastel --force-color color`"
    );
    assert!(
        color_text.contains("Hex: #ff0000"),
        "expected the color panel, got machine-readable text"
    );
    assert!(color_text.contains("Name: red"));
    assert_ne!(color_text, "hsl(0,100.0%,50.0%)\n");

    let mut list_cmd = pastel();
    list_cmd.args(["-f", "list"]);
    let list_text = stdout_of(&mut list_cmd);
    assert!(
        list_text.contains('\x1b'),
        "expected ANSI colors in `pastel -f list`"
    );
    assert!(
        list_text.contains(" red"),
        "expected the red swatch in `pastel -f list`"
    );

    let mut plain_cmd = pastel();
    plain_cmd.arg("list");
    let plain_text = stdout_of(&mut plain_cmd);
    assert!(
        !plain_text.contains('\x1b'),
        "unforced list on a pipe must stay plain so it can be composed"
    );
    assert!(plain_text.lines().any(|line| line == "red"));
}
