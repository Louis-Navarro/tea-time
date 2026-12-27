# Tea

An open-source, local-first time tracker for macOS. Track work with a timer or add it manually, organize entries by project and tag, and see what to bill based on the time you logged. Tea runs offline without an account, a server, or cloud sync.

## Installation

### One line installation

You can download the DMG installer in the release section.

### Build from source

On a Mac, you'll need a current stable Rust toolchain with Cargo and a recent version of Xcode with the asset catalog tools for Icon Composer. The first build may need internet access to download dependencies; the app itself works offline.

From the folder containing `Cargo.toml` and `Makefile`, run:

```sh
make package
open Tea.app
```

`make package` runs the tests and creates both `Tea.app` and `dist/Tea.zip`.

### Run and archive in Xcode

Open `Tea.xcodeproj`, select the **Tea** scheme and **My Mac**, then choose **Product → Run**. Choose **Product → Archive** to build a release archive and open it in Organizer.

The project builds for your Mac’s architecture, targets macOS 12 or later, and signs locally by default. To distribute the archive, configure your Apple Developer team and distribution signing in Xcode.

## Usage

1. In **Projects**, choose **+ New project** and set its hourly rate. In **Tags**, create labels you want to reuse across projects.
2. In **Time tracker**, describe your work, choose a project and any tags, then click **Start**. The project supplies the default hourly rate; you can change it for this entry or turn off **Billable**. When you're done, click **Stop** to save the entry.
3. Use **+ Add time** to log work after the fact. Enter a start date and time and a duration. To correct a saved entry, click **Edit** beside it in **Time tracker**.
4. Open **Reports** to see time and earnings by project. Choose a week or **All time**, then filter by project, tag, or billable status. **Export CSV** saves the matching entries; **Settings → Export all entries as CSV** saves the full history.

## Features

- **Menu bar timer.** While Tea is open, click the cup in the macOS menu bar to start the current draft or stop and save the running task. The cup turns red while tracking. Use **Open Tea** to bring the window back, even when minimized.
- **A timer that keeps counting when Tea is closed.** Reopen the app to stop it, or use the play button beside a past entry to start a new session with the same description, project, and tags.
- **Project rates and automatic billing totals.** Tea multiplies billable time by the entry's hourly rate and adds up the amounts for your report. Changing a project's default rate leaves saved entries at their recorded rates.
- **Multiple tags per entry.** Use tags for clients, work types, or anything else you want to filter across projects.
- **One billing currency.** Set a three-letter currency code in **Settings**. Changing the code changes the label on amounts without converting them.

## Privacy and local storage

Tea saves your entries, projects, tags, billing currency, and timer state on your Mac in `~/Library/Application Support/Tempo Local/ledger.json`. The folder keeps its original name so existing records carry over to Tea. Using the timer, viewing reports, and exporting CSV files all work without an internet connection.

## Development and license

Tea is written in Rust and uses [egui](https://www.egui.rs/) for its desktop interface. Run the tests without packaging the app:

```sh
cargo test --locked --release
```

Tea is licensed under the [Apache License 2.0](LICENSE).
