use std::{fs, process::Command};

#[test]
fn diagnostics_handle_all_line_endings_and_unicode_columns() {
    let path = std::env::temp_dir().join(format!("rill-diagnostics-{}.rill", std::process::id()));
    for newline in ["\n", "\r\n", "\r"] {
        for (statement, expected) in [
            ("print(missing)", "2:7: undefined variable 'missing'"),
            ("print(\"é\" missing)", "2:11: expected ')'"),
            ("print(false && 1)", "2:7: '&&' requires boolean operands"),
            (
                "print(false && missing)",
                "2:16: undefined variable 'missing'",
            ),
            ("print(true &&)", "2:14: expected an expression"),
            ("print(true & false)", "2:12: unexpected character '&'"),
            ("print(true || 1)", "2:7: '||' requires boolean operands"),
            (
                "print(true || missing)",
                "2:15: undefined variable 'missing'",
            ),
        ] {
            fs::write(&path, format!("let x = 1{newline}{statement}")).unwrap();
            let output = Command::new(env!("CARGO_BIN_EXE_rill"))
                .arg(&path)
                .output()
                .unwrap();
            fs::remove_file(&path).unwrap();

            assert_eq!(output.status.code(), Some(1));
            assert!(output.stdout.is_empty());
            assert_eq!(
                String::from_utf8(output.stderr).unwrap(),
                format!("rill: {}:{expected}\n", path.display()),
                "newline: {newline:?}",
            );
        }
    }
}
