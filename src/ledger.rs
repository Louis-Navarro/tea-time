use chrono::{Local, NaiveDateTime};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Clone, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    pub rate: u64,
    pub color: [u8; 3],
}
impl Default for Item {
    fn default() -> Self {
        let [r, g, b, _] = crate::colours::PRIMARY.to_array();
        Self {
            name: String::new(),
            rate: 0,
            color: [r, g, b],
        }
    }
}
#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub text: String,
    pub project: String,
    pub tags: Vec<String>,
    pub bill: bool,
    pub rate: u64,
    pub start: NaiveDateTime,
    pub seconds: u64,
}
impl Entry {
    pub fn amount(&self) -> u64 {
        if self.bill {
            ((self.seconds as u128 * self.rate as u128 + 1800) / 3600) as u64
        } else {
            0
        }
    }
    pub fn uses(&self, project: bool, name: &str) -> bool {
        if project {
            self.project == name
        } else {
            self.tags.iter().any(|t| t == name)
        }
    }
}
pub fn duration(n: u64) -> String {
    format!("{:02}:{:02}:{:02}", n / 3600, n / 60 % 60, n % 60)
}
pub fn parse_time(s: &str) -> Option<u64> {
    let v = s
        .trim()
        .split(':')
        .map(str::parse::<u64>)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    if !(2..=3).contains(&v.len()) || v[0] > 99999 || v[1..].iter().any(|x| *x >= 60) {
        return None;
    }
    Some(v[0] * 3600 + v[1] * 60 + v.get(2).unwrap_or(&0)).filter(|n| *n > 0)
}
pub fn price(n: u64) -> String {
    format!("{}.{:02}", n / 100, n % 100)
}
pub fn rate(s: &str) -> Option<u64> {
    let s = s.trim();
    let (h, l) = s.split_once('.').unwrap_or((s, ""));
    if l.len() > 2 || !l.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let units = h.parse::<u64>().ok()?;
    if units > 9999999 {
        return None;
    }
    Some(units * 100 + format!("{l:0<2}").parse::<u64>().ok()?)
}
#[derive(Serialize, Deserialize)]
pub struct Ledger {
    pub projects: Vec<Item>,
    pub tags: Vec<Item>,
    pub entries: Vec<Entry>,
    pub currency: String,
    pub draft: Entry,
    pub running: Option<i64>,
}
impl Ledger {
    pub fn load(path: &Path) -> io::Result<Self> {
        match fs::read(path) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self {
                projects: vec![],
                tags: vec![],
                entries: vec![],
                currency: "USD".into(),
                draft: Entry::default(),
                running: None,
            }),
            Err(e) => Err(e),
        }
    }
    pub fn store(&self, path: &Path) -> io::Result<()> {
        use std::io::Write;
        let tmp = path.with_extension("tmp");
        let mut f = fs::File::create(&tmp)?;
        f.write_all(&serde_json::to_vec(self)?)?;
        f.sync_all()?;
        fs::rename(tmp, path)
    }
    pub fn toggle(&mut self, now: i64) {
        if let Some(start) = self.running.take() {
            self.draft.seconds = (now - start).max(1) as u64;
            self.entries.push(std::mem::take(&mut self.draft));
        } else {
            self.running = Some(now);
            self.draft.start = chrono::DateTime::from_timestamp(now, 0)
                .unwrap()
                .with_timezone(&Local)
                .naive_local();
        }
    }
    pub fn items(&self, p: bool) -> &[Item] {
        if p { &self.projects } else { &self.tags }
    }
    pub fn update(&mut self, p: bool, index: Option<usize>, item: Item) {
        let items = if p {
            &mut self.projects
        } else {
            &mut self.tags
        };
        if let Some(i) = index {
            let old = &items[i].name;
            if p && self.running.is_none() && self.draft.project == *old {
                self.draft.rate = item.rate;
                self.draft.bill = item.rate > 0;
            }
            for e in self.entries.iter_mut().chain([&mut self.draft]) {
                if p && e.project == *old {
                    e.project = item.name.clone()
                }
                if !p {
                    for t in &mut e.tags {
                        if t == old {
                            *t = item.name.clone()
                        }
                    }
                }
            }
            items[i] = item;
        } else {
            items.push(item)
        }
    }
    pub fn totals(&self, ids: &[usize]) -> (u64, u64, u64) {
        ids.iter()
            .map(|&i| &self.entries[i])
            .fold((0, 0, 0), |(s, b, c), e| {
                (
                    s + e.seconds,
                    b + if e.bill { e.seconds } else { 0 },
                    c + e.amount(),
                )
            })
    }
    pub fn csv(&self, ids: &[usize]) -> String {
        let mut out = String::from(
            "\u{feff}Date,Start,Description,Project,Tags,Duration,Billable,Hourly rate,Amount,Currency\r\n",
        );
        for &i in ids {
            let e = &self.entries[i];
            let fields = [
                e.start.date().to_string(),
                e.start.time().to_string(),
                e.text.clone(),
                e.project.clone(),
                e.tags.join(", "),
                duration(e.seconds),
                if e.bill { "Yes" } else { "No" }.into(),
                price(e.rate),
                price(e.amount()),
                self.currency.clone(),
            ];
            out.push_str(
                &fields
                    .iter()
                    .map(|s| {
                        let guard = if s.trim_start().starts_with(['=', '+', '-', '@']) {
                            "'"
                        } else {
                            ""
                        };
                        format!("\"{guard}{}\"", s.replace('"', "\"\""))
                    })
                    .collect::<Vec<_>>()
                    .join(","),
            );
            out.push_str("\r\n");
        }
        out
    }
}

#[test]
fn offline_session() {
    let path = std::env::current_dir()
        .unwrap()
        .join(format!("target/check-{}.json", std::process::id()));
    let mut db = Ledger::load(&path).unwrap();
    db.draft = Entry {
        project: "Design".into(),
        tags: vec!["Client".into()],
        rate: rate("82.5").unwrap(),
        bill: true,
        ..Default::default()
    };
    db.update(
        true,
        None,
        Item {
            name: "Design".into(),
            rate: 8250,
            ..Default::default()
        },
    );
    db.toggle(1700000000);
    db.store(&path).unwrap();
    let mut db = Ledger::load(&path).unwrap();
    fs::remove_file(path).unwrap();
    db.toggle(1700005400);
    db.update(
        true,
        Some(0),
        Item {
            name: "Web".into(),
            rate: 9500,
            ..Default::default()
        },
    );
    assert_eq!(db.entries[0].project, "Web");
    assert!(
        db.csv(&[0])
            .contains("\"Client\",\"01:30:00\",\"Yes\",\"82.50\",\"123.75\"")
    );
    db.entries.push(Entry {
        bill: false,
        rate: 9500,
        seconds: 3600,
        ..Default::default()
    });
    db.entries.push(Entry {
        bill: true,
        rate: 9500,
        seconds: parse_time("00:30").unwrap(),
        ..Default::default()
    });
    assert_eq!(db.totals(&[0, 1, 2]), (10800, 7200, 17125));
    assert_eq!(parse_time("0:70"), None);
    assert_eq!(rate("1.234"), None);
}
