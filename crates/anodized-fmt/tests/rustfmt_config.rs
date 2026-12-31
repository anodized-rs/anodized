use std::{fs, process::Command};

use anodized_fmt::Config;

#[test]
fn resolve_rustfmt_settings_per_file() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    let nested = root.join("nested");
    fs::create_dir(&nested).unwrap();
    fs::write(
        root.join("rustfmt.toml"),
        "max_width = 88\ntab_spaces = 2\n",
    )
    .unwrap();
    fs::write(
        nested.join(".rustfmt.toml"),
        "max_width = 72\ntab_spaces = 8\nhard_tabs = true\n",
    )
    .unwrap();
    let files = [
        (root.join("root.rs"), 88, 2, false),
        (nested.join("inner file.rs"), 72, 8, true),
    ];
    for (path, ..) in &files {
        fs::write(
            path,
            "mod m {\n#[spec(pure,requires:[true,false])]\nfn f() {}\n}\n",
        )
        .unwrap();
        assert!(
            Command::new("rustfmt")
                .arg(path)
                .status()
                .unwrap()
                .success()
        );
    }

    let cli = env!("CARGO_BIN_EXE_anodized-fmt");
    let mut check = Command::new(cli);
    check.args(["--check", "--quiet"]).arg(root);
    assert_eq!(check.status().unwrap().code(), Some(1));

    let output = Command::new(cli).arg(root).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for (path, width, indent, hard_tabs) in files {
        let printed = Command::new(cli)
            .args(["--print-config", "current"])
            .arg(&path)
            .output()
            .unwrap();
        assert!(
            printed.status.success(),
            "{}",
            String::from_utf8_lossy(&printed.stderr)
        );
        let config: Config = toml::from_slice(&printed.stdout).unwrap();
        assert_eq!(
            (config.max_width, config.tab_spaces, config.hard_tabs),
            (width, indent, hard_tabs)
        );
        let unit = if hard_tabs {
            String::from("\t")
        } else {
            " ".repeat(indent)
        };
        let expected = "mod m {
    #[spec(
        pure,
        requires: [
            true,
            false,
        ],
    )]
    fn f() {}
}
"
        .replace("    ", &unit);
        assert_eq!(fs::read_to_string(path).unwrap(), expected);
    }
    assert!(check.status().unwrap().success());
}
