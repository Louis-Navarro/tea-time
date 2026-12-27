use std::{collections::HashMap, env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=icon.svg");
    println!("cargo:rerun-if-changed=colours.css");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    // Compile the supplied --name: #rrggbb; declarations into native colours.
    let mut colours = String::new();
    let mut palette = HashMap::new();
    for line in include_str!("colours.css").lines() {
        let Some(declaration) = line.trim().strip_prefix("--") else {
            continue;
        };
        let (name, value) = declaration.split_once(':').expect("CSS colour declaration");
        let name = name.trim().replace('-', "_").to_ascii_uppercase();
        assert!(name.bytes().all(|b| b.is_ascii_uppercase() || b == b'_'));
        let value = value.trim().trim_end_matches(';');
        let hex = value.strip_prefix('#').unwrap();
        assert_eq!(hex.len(), 6, "Expected #rrggbb for {name}");
        let [_, r, g, b] = u32::from_str_radix(hex, 16).unwrap().to_be_bytes();
        colours.push_str(&format!(
            "pub const {name}: Color32 = Color32::from_rgb({r}, {g}, {b});\n"
        ));
        palette.insert(name, value.to_ascii_uppercase());
    }
    fs::write(out.join("colours.rs"), colours).unwrap();

    let recording = include_str!("icon.svg")
        .replace(&palette["PRIMARY"], &palette["RECORDING"])
        .replace(&palette["BACKGROUND"], &palette["RECORDING_BG"]);
    assert!(
        recording.contains(&palette["RECORDING"]),
        "Missing recording colour on Tea icon"
    );
    let recording_path = out.join("recording.svg");
    fs::write(&recording_path, recording).unwrap();
    for (svg, png) in [
        (PathBuf::from("icon.svg"), "icon.png"),
        (recording_path, "recording.png"),
    ] {
        let status = Command::new("sips")
            .args(["-s", "format", "png"])
            .arg(svg)
            .arg("--out")
            .arg(out.join(png))
            .status()
            .expect("sips is required to render icon.svg");
        assert!(status.success(), "Could not render {png}");
    }
}
