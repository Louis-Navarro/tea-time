use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=icon.svg");
    println!("cargo:rerun-if-changed=colours.css");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let status = Command::new("sips")
        .args(["-s", "format", "png", "icon.svg", "--out"])
        .arg(out.join("icon.png"))
        .status()
        .expect("sips is required to render icon.svg");
    assert!(status.success(), "Could not render icon.svg");

    // Compile the supplied --name: #rrggbb; declarations into native colours.
    let mut colours = String::new();
    for line in include_str!("colours.css").lines() {
        let Some(declaration) = line.trim().strip_prefix("--") else {
            continue;
        };
        let (name, value) = declaration.split_once(':').expect("CSS colour declaration");
        let name = name.trim().replace('-', "_").to_ascii_uppercase();
        assert!(name.bytes().all(|b| b.is_ascii_uppercase() || b == b'_'));
        let hex = value
            .trim()
            .trim_end_matches(';')
            .strip_prefix('#')
            .unwrap();
        assert_eq!(hex.len(), 6, "Expected #rrggbb for {name}");
        let [_, r, g, b] = u32::from_str_radix(hex, 16).unwrap().to_be_bytes();
        colours.push_str(&format!(
            "pub const {name}: Color32 = Color32::from_rgb({r}, {g}, {b});\n"
        ));
    }
    fs::write(out.join("colours.rs"), colours).unwrap();
}
