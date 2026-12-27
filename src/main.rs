mod ledger;
#[cfg(target_os = "macos")]
mod menu_bar;
pub mod colours {
    use eframe::egui::Color32;
    include!(concat!(env!("OUT_DIR"), "/colours.rs"));
}
use chrono::{Datelike, Days, Local, NaiveDate, NaiveDateTime};
use colours::*;
use eframe::egui::*;
use ledger::*;
use std::{fs, path::PathBuf};

const PAGES: [&str; 5] = ["Time tracker", "Reports", "Projects", "Tags", "Settings"];
struct Desktop {
    app: App,
    #[cfg(target_os = "macos")]
    menu: menu_bar::MenuBar,
}

impl eframe::App for Desktop {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        #[cfg(target_os = "macos")]
        let toggle = self.menu.take_toggle();
        #[cfg(target_os = "macos")]
        if let Some(now) = toggle {
            self.app.toggle_timer(now);
        }
        self.app.draw(ctx);
        #[cfg(target_os = "macos")]
        {
            self.menu.set_running(self.app.db.running.is_some());
            if toggle.is_some() && self.app.dirty {
                // Bring a failed save to the user's attention even when minimized.
                self.menu.open_window();
            }
        }
    }
}
impl App {
    fn draw(&mut self, ctx: &Context) {
        SidePanel::left("nav")
            .exact_width(178.)
            .resizable(false)
            .frame(Frame::new().fill(SURFACE).inner_margin(16))
            .show(ctx, |ui| {
                ui.add_space(12.);
                ui.horizontal(|ui| {
                    ui.add(Image::new((self.logo.id(), Vec2::splat(36.))).corner_radius(8));
                    ui.label(RichText::new("Tea").strong().size(24.));
                });
                for (i, name) in PAGES.iter().enumerate() {
                    if i == 0 || i == 2 {
                        ui.add_space(22.);
                        caption(ui, if i == 0 { "TRACK" } else { "MANAGE" });
                    }
                    let active = self.page == i;
                    if ui
                        .add_sized(
                            [ui.available_width(), 40.],
                            Button::new(
                                RichText::new(*name)
                                    .color(if active { PRIMARY_HOVER } else { TEXT })
                                    .strong(),
                            )
                            .fill(if active { BACKGROUND } else { SURFACE })
                            .stroke(Stroke::NONE)
                            .corner_radius(8),
                        )
                        .clicked()
                    {
                        self.page = i
                    }
                }
                ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                    ui.colored_label(SUCCESS, "•   Local only");
                });
            });
        CentralPanel::default().frame(Frame::new().fill(BACKGROUND).inner_margin(26)).show(ctx,|ui|{
 ui.horizontal(|ui|{
 ui.label(RichText::new(PAGES[self.page]).strong().size(26.));
 ui.with_layout(Layout::right_to_left(Align::Center),|ui|{
 if self.page<2{
 if let Some(d)=self.week{
 if ui.button("▶").on_hover_text("Next week").clicked(){self.week=d.checked_add_days(Days::new(7))}
 }
 let label=match self.week{
 None=>"All time".into(),Some(d) if d==monday()=>"This week".into(),
 Some(d)=>format!("{} – {}",d.format("%b %d"),(d+Days::new(6)).format("%b %d, %Y"))
 };
 ComboBox::from_id_salt("range").selected_text(label).show_ui(ui,|ui|{
 ui.selectable_value(&mut self.week,Some(monday()),"This week");
 ui.selectable_value(&mut self.week,Some(monday()-Days::new(7)),"Last week");
 ui.selectable_value(&mut self.week,None,"All time");
 });
 if let Some(d)=self.week{
 if ui.button("◀").on_hover_text("Previous week").clicked(){self.week=d.checked_sub_days(Days::new(7))}
 }
 }else if self.page<4&&action(ui,if self.page==2{"+ New project"}else{"+ New tag"},PRIMARY){
 self.edit=Some(Editor::new(None,Item::default(),Entry::default()))
 }
 });
 });
 if !self.error.is_empty(){
 ui.horizontal_wrapped(|ui|{
 ui.label(RichText::new(&self.error).color(ERROR).background_color(ERROR_BG));
 if ui.button("Dismiss").clicked(){self.error.clear()}
 });
 }
 ui.add_space(16.);
 ScrollArea::vertical().id_salt(self.page).show(ui,|ui|{
 ui.set_width(ui.available_width());
 match self.page{
 0|1=>self.history(ui),
 2|3=>self.manage(ui),
 _=>{card().show(ui,|ui|{
 ui.set_width(ui.available_width());
 ui.heading("Billing currency");
 caption(ui,"Enter a three-letter currency code. Prices are not converted.");
 ui.horizontal(|ui|{
 ui.add(TextEdit::singleline(&mut self.currency).desired_width(86.).char_limit(3));
 if action(ui,"Apply",PRIMARY){
 if self.currency.len()==3&&self.currency.bytes().all(|c|c.is_ascii_alphabetic()){
 self.currency.make_ascii_uppercase(); self.db.currency=self.currency.clone();self.dirty=true;
 }else{self.error="Enter three letters, for example USD or EUR.".into()}
 }
 });
 ui.separator();
 ui.heading("Local storage");
 ui.label("Your records are saved on this Mac. The timer keeps counting while the app is closed.");
 if ui.button("Export all entries as CSV").clicked(){self.export(&(0..self.db.entries.len()).collect::<Vec<_>>())}
 });}
 }
 });
 });
        if let Some(ed) = self.edit.take() {
            self.editor(ctx, ed)
        }
        if self.dirty {
            match self.db.store(&self.path) {
                Ok(()) => {
                    self.dirty = false;
                    if self.error.starts_with("Unsaved") {
                        self.error.clear()
                    }
                }
                Err(e) => {
                    self.error =
                        format!("Unsaved changes: {e}. Free disk space or export before quitting.");
                    ctx.request_repaint_after(std::time::Duration::from_secs(2));
                }
            }
        }
    }
}
fn icon() -> IconData {
    eframe::icon_data::from_png_bytes(include_bytes!(concat!(env!("OUT_DIR"), "/icon.png")))
        .expect("Invalid Tea icon")
}
fn setup(ctx: &Context, icon: IconData) -> TextureHandle {
    ctx.set_theme(Theme::Light);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = vec2(10., 10.);
        s.spacing.button_padding = vec2(10., 7.);
        s.spacing.interact_size.y = 30.;
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(15.));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(15.));

        let v = &mut s.visuals;
        v.panel_fill = BACKGROUND;
        v.window_fill = SURFACE;
        v.window_stroke.color = BORDER;
        v.extreme_bg_color = SURFACE;
        v.faint_bg_color = BACKGROUND;
        v.hyperlink_color = PRIMARY_HOVER;
        v.selection.bg_fill = SECONDARY;
        v.selection.stroke.color = PRIMARY_HOVER;
        v.text_cursor.stroke.color = PRIMARY;
        v.warn_fg_color = WARNING;
        v.error_fg_color = ERROR;
        let w = &mut v.widgets;
        for (state, fill, border) in [
            (&mut w.noninteractive, SURFACE, BORDER),
            (&mut w.inactive, BACKGROUND, BORDER),
            (&mut w.hovered, BORDER, PRIMARY),
            (&mut w.active, SECONDARY, PRIMARY_HOVER),
            (&mut w.open, BORDER, PRIMARY),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::new(1_f32, border);
            state.fg_stroke.color = TEXT;
        }
    });
    ctx.load_texture(
        "Tea",
        ColorImage::from(icon),
        TextureOptions::LINEAR.with_mipmap_mode(Some(TextureFilter::Linear)),
    )
}
fn main() {
    let icon = icon();
    let opts = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            // An empty icon disables eframe's runtime override of the macOS bundle icon.
            .with_icon(IconData::default())
            .with_inner_size([1130., 760.])
            .with_min_inner_size([965., 650.]),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Tea",
        opts,
        Box::new(move |cc| {
            let logo = setup(&cc.egui_ctx, icon);
            let app = App::open(logo).map_err(|e| std::io::Error::other(e.to_string()))?;
            Ok(Box::new(Desktop {
                app,
                #[cfg(target_os = "macos")]
                menu: menu_bar::MenuBar::new(&cc.egui_ctx),
            }))
        }),
    );
    if let Err(e) = result {
        rfd::MessageDialog::new()
            .set_title("Tea could not open")
            .set_description(format!(
                "Check whether Tea is already open and your data folder is accessible.\n{e}"
            ))
            .show();
        std::process::exit(1);
    }
}
fn card() -> Frame {
    Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1_f32, BORDER))
        .corner_radius(12)
        .inner_margin(18)
}
fn action(ui: &mut Ui, name: &str, color: Color32) -> bool {
    ui.scope(|ui| {
        let widgets = &mut ui.visuals_mut().widgets;
        widgets.inactive.weak_bg_fill = color;
        widgets.hovered.weak_bg_fill = if color == PRIMARY {
            PRIMARY_HOVER
        } else {
            color
        };
        widgets.active.weak_bg_fill = widgets.hovered.weak_bg_fill;
        ui.add(
            Button::new(RichText::new(name).color(Color32::WHITE).strong())
                .stroke(Stroke::NONE)
                .corner_radius(7)
                .min_size(vec2(86., 34.)),
        )
        .clicked()
    })
    .inner
}
fn caption(ui: &mut Ui, t: &str) {
    ui.label(RichText::new(t).size(12.).color(TEXT_MUTED));
}
fn field(ui: &mut Ui, label: &str, value: &mut String) {
    caption(ui, label);
    ui.add(
        TextEdit::singleline(value)
            .desired_width(f32::INFINITY)
            .hint_text(label),
    );
}
fn monday() -> NaiveDate {
    let d = Local::now().date_naive();
    d - Days::new(d.weekday().num_days_from_monday() as u64)
}
fn select(ui: &mut Ui, label: &str, value: &mut String, items: &[Item]) -> bool {
    let before = value.clone();
    ComboBox::from_id_salt(label)
        .width(138.)
        .truncate()
        .selected_text(if value.is_empty() {
            label
        } else {
            value.as_str()
        })
        .show_ui(ui, |ui| {
            ui.selectable_value(value, String::new(), label);
            for item in items {
                ui.selectable_value(value, item.name.clone(), &item.name);
            }
        });
    before != *value
}
fn project(ui: &mut Ui, e: &mut Entry, items: &[Item]) {
    if select(ui, "No project", &mut e.project, items) {
        e.rate = items
            .iter()
            .find(|p| p.name == e.project)
            .map_or(0, |p| p.rate);
        e.bill = e.rate > 0;
    }
}
fn tags(ui: &mut Ui, e: &mut Entry, items: &[Item]) {
    ui.menu_button(format!("Tags ({})  ⏷", e.tags.len()), |ui| {
        if items.is_empty() {
            ui.label("Create a tag in Tags.");
        }
        ScrollArea::vertical().max_height(240.).show(ui, |ui| {
            for t in items {
                let mut on = e.tags.contains(&t.name);
                if ui.checkbox(&mut on, &t.name).changed() {
                    if on {
                        e.tags.push(t.name.clone())
                    } else {
                        e.tags.retain(|n| n != &t.name)
                    }
                }
            }
        });
    });
}
struct Editor {
    index: Option<usize>,
    item: Item,
    entry: Entry,
    amount: String,
    start: String,
    length: String,
    new_tags: String,
    error: String,
    delete: bool,
}
impl Editor {
    fn new(index: Option<usize>, item: Item, entry: Entry) -> Self {
        Self {
            index,
            amount: price(item.rate.max(entry.rate)),
            start: entry.start.format("%Y-%m-%d %H:%M:%S").to_string(),
            length: duration(entry.seconds),
            entry,
            item,
            new_tags: String::new(),
            error: String::new(),
            delete: false,
        }
    }
}
#[derive(Default)]
struct Filter {
    project: String,
    tag: String,
    billing: usize,
}
struct App {
    logo: TextureHandle,
    db: Ledger,
    path: PathBuf,
    _lock: fs::File,
    page: usize,
    week: Option<NaiveDate>,
    filter: Filter,
    edit: Option<Editor>,
    currency: String,
    error: String,
    dirty: bool,
}
impl App {
    fn open(logo: TextureHandle) -> Result<Self, Box<dyn std::error::Error>> {
        // Keep the original ledger and session lock across the rename.
        let dir =
            PathBuf::from(std::env::var("HOME")?).join("Library/Application Support/Tempo Local");
        fs::create_dir_all(&dir)?;
        let lock = fs::File::create(dir.join("session.lock"))?;
        lock.try_lock()?;
        let path = dir.join("ledger.json");
        let db = Ledger::load(&path)?;
        Ok(Self {
            logo,
            currency: db.currency.clone(),
            db,
            path,
            _lock: lock,
            page: 0,
            week: Some(monday()),
            filter: Filter::default(),
            edit: None,
            error: String::new(),
            dirty: false,
        })
    }
    fn visible(&self) -> Vec<usize> {
        let f = &self.filter;
        let mut ids: Vec<_> = self
            .db
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                self.week
                    .is_none_or(|d| (0..7).contains(&(e.start.date() - d).num_days()))
                    && (f.project.is_empty() || e.project == f.project)
                    && (f.tag.is_empty() || e.tags.contains(&f.tag))
                    && (f.billing == 0 || e.bill == (f.billing == 1))
            })
            .map(|(i, _)| i)
            .collect();
        ids.sort_by_key(|&i| std::cmp::Reverse(self.db.entries[i].start));
        ids
    }
    fn reveal(&mut self, i: usize) {
        if !self.visible().contains(&i) {
            self.week = None;
            self.filter = Filter::default()
        }
    }
    fn timer(&mut self, ui: &mut Ui) {
        let now = Local::now().timestamp();
        let active = self.db.running;
        if active.is_some() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(500))
        }
        let e = &mut self.db.draft;
        let before = (e.project.clone(), e.tags.clone(), e.bill, e.rate);
        let mut toggle = false;
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let text = ui.add(
                    TextEdit::singleline(&mut e.text)
                        .hint_text("What are you working on?")
                        .desired_width(ui.available_width() - 250.)
                        .char_limit(250),
                );
                self.dirty |= text.changed();
                toggle = text.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    toggle |= if active.is_some() {
                        action(ui, "■   Stop", RECORDING)
                    } else {
                        action(ui, "▶   Start", PRIMARY)
                    };
                    ui.label(
                        RichText::new(duration(active.map_or(0, |t| (now - t).max(0) as u64)))
                            .monospace()
                            .color(if active.is_some() { RECORDING } else { TEXT })
                            .size(21.)
                            .strong(),
                    );
                });
            });
            ui.horizontal_wrapped(|ui| {
                project(ui, e, &self.db.projects);
                tags(ui, e, &self.db.tags);
                ui.checkbox(&mut e.bill, "Billable");
                if e.bill {
                    ui.label(&self.db.currency);
                    ui.add(
                        DragValue::new(&mut e.rate)
                            .range(0..=999999900)
                            .custom_formatter(|n, _| price(n as u64))
                            .custom_parser(|s| rate(s).map(|v| v as f64)),
                    );
                    caption(ui, "per hour");
                }
            });
        });
        self.dirty |= before != (e.project.clone(), e.tags.clone(), e.bill, e.rate);
        if toggle {
            self.toggle_timer(now);
        }
    }
    fn toggle_timer(&mut self, now: i64) {
        self.db.toggle(now);
        self.dirty = true;
        if self.db.running.is_none() {
            self.reveal(self.db.entries.len() - 1);
        }
    }
    fn export(&mut self, ids: &[usize]) {
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name("Tea.csv")
            .add_filter("CSV", &["csv"])
            .save_file()
        {
            if let Err(e) = fs::write(path, self.db.csv(ids)) {
                self.error = format!("Could not export: {e}")
            }
        }
    }
    fn summary(&self, ui: &mut Ui, ids: &[usize]) {
        let (total, billed, cents) = self.db.totals(ids);
        card().show(ui, |ui| {
            ui.columns(3, |cols| {
                for (col, (label, value, color)) in cols.iter_mut().zip([
                    ("Total time", duration(total), PRIMARY),
                    ("Billable time", duration(billed), INFO),
                    (
                        "Earnings",
                        format!("{} {}", self.db.currency, price(cents)),
                        SUCCESS,
                    ),
                ]) {
                    col.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(4., 44.), Sense::hover());
                        ui.painter().rect_filled(r, 2., color);
                        ui.vertical(|ui| {
                            caption(ui, label);
                            ui.label(RichText::new(value).size(21.).strong());
                        });
                    });
                }
            });
        });
    }
    fn history(&mut self, ui: &mut Ui) {
        if self.page == 0 {
            self.timer(ui);
            ui.add_space(8.);
        }
        let ids = self.visible();
        self.summary(ui, &ids);
        ui.add_space(8.);
        ui.horizontal_wrapped(|ui| {
            select(
                ui,
                "All projects",
                &mut self.filter.project,
                &self.db.projects,
            );
            select(ui, "All tags", &mut self.filter.tag, &self.db.tags);
            let list = ["All entries", "Billable", "Non-billable"];
            ComboBox::from_id_salt("billing")
                .selected_text(list[self.filter.billing])
                .show_index(ui, &mut self.filter.billing, 3, |i| list[i]);
            if ui.link("Clear").clicked() {
                self.filter = Filter::default()
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.page == 1 {
                    if action(ui, "Export CSV", PRIMARY) {
                        self.export(&ids)
                    }
                } else if action(ui, "+ Add time", PRIMARY) {
                    let mut e = self.db.draft.clone();
                    e.start = Local::now().naive_local();
                    if let Some(d) = self.week.filter(|d| *d != monday()) {
                        e.start = d.and_time(e.start.time())
                    }
                    e.seconds = 3600;
                    self.edit = Some(Editor::new(None, Item::default(), e));
                }
            });
        });
        ui.add_space(6.);
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            if ids.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(42.);
                    ui.add(Image::new((self.logo.id(), Vec2::splat(96.))).corner_radius(21));
                    ui.add_space(9.);
                    ui.heading(if self.db.entries.is_empty() {
                        "No time entries yet"
                    } else {
                        "No matching entries"
                    });
                    caption(
                        ui,
                        if self.db.entries.is_empty() {
                            "Start the timer or add time manually in Time tracker."
                        } else {
                            "Try a different week or clear the filters."
                        },
                    );
                    ui.add_space(52.);
                });
            } else if self.page == 1 {
                ui.heading("By project");
                let mut groups = std::collections::BTreeMap::new();
                for i in ids {
                    groups
                        .entry(&self.db.entries[i].project)
                        .or_insert_with(Vec::new)
                        .push(i)
                }
                for (name, group) in groups {
                    ui.separator();
                    self.row(
                        ui,
                        if name.is_empty() { "No project" } else { name },
                        &group,
                    );
                }
            } else {
                let mut resume = false;
                for group in ids.chunk_by(|&a, &b| {
                    self.db.entries[a].start.date() == self.db.entries[b].start.date()
                }) {
                    let day = self.db.entries[group[0]].start.date();
                    self.row(ui, &day.format("%A, %b %d, %Y").to_string(), group);
                    for &i in group {
                        ui.separator();
                        let e = &self.db.entries[i];
                        let mut repeat = false;
                        ui.push_id(i, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(ui.available_width() - 370.);
                                    if ui
                                        .link(if e.text.is_empty() {
                                            "No description"
                                        } else {
                                            &e.text
                                        })
                                        .clicked()
                                    {
                                        self.edit =
                                            Some(Editor::new(Some(i), Item::default(), e.clone()))
                                    }
                                    caption(ui, &format!("{}   {}", e.project, e.tags.join(" · ")));
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.button("Edit").clicked() {
                                        self.edit =
                                            Some(Editor::new(Some(i), Item::default(), e.clone()))
                                    }
                                    repeat = ui
                                        .add_enabled(self.db.running.is_none(), Button::new("▶"))
                                        .on_hover_text("Continue entry")
                                        .clicked();
                                    ui.strong(duration(e.seconds));
                                    ui.label(if e.bill {
                                        format!("{} {}", self.db.currency, price(e.amount()))
                                    } else {
                                        "—".into()
                                    });
                                    caption(ui, &e.start.format("%H:%M").to_string());
                                });
                            })
                        });
                        if repeat {
                            self.db.draft = e.clone();
                            if let Some(p) = self.db.projects.iter().find(|p| p.name == e.project) {
                                self.db.draft.rate = p.rate
                            }
                            resume = true;
                        }
                    }
                }
                if resume {
                    self.toggle_timer(Local::now().timestamp());
                }
            }
        });
    }
    fn row(&self, ui: &mut Ui, name: &str, ids: &[usize]) {
        let (s, _, c) = self.db.totals(ids);
        ui.horizontal_wrapped(|ui| {
            ui.strong(name);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.strong(format!(
                    "{}     ·     {} {}",
                    duration(s),
                    self.db.currency,
                    price(c)
                ));
            });
        });
    }
    fn manage(&mut self, ui: &mut Ui) {
        let p = self.page == 2;
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            let items = self.db.items(p);
            if items.is_empty() {
                ui.label(if p {
                    "Create a project to set its hourly rate."
                } else {
                    "Create tags to organize your time entries."
                });
            }
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    ui.separator();
                }
                let ids: Vec<_> = self
                    .db
                    .entries
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| e.uses(p, &item.name))
                    .map(|(i, _)| i)
                    .collect();
                ui.push_id(i, |ui| {
                    ui.horizontal(|ui| {
                        let [r, g, b] = item.color;
                        ui.colored_label(Color32::from_rgb(r, g, b), RichText::new("•").size(22.));
                        ui.strong(&item.name);
                        if p {
                            caption(ui, &format!("{} {}/hr", self.db.currency, price(item.rate)))
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Edit").clicked() {
                                self.edit =
                                    Some(Editor::new(Some(i), item.clone(), Entry::default()))
                            }
                            let (s, _, c) = self.db.totals(&ids);
                            ui.label(format!(
                                "{}   ·   {} {}",
                                duration(s),
                                self.db.currency,
                                price(c)
                            ));
                        });
                    })
                });
            }
        });
    }
    fn editor(&mut self, ctx: &Context, mut ed: Editor) {
        let p = self.page == 2;
        let used = ed.index.is_some_and(|i| {
            self.page != 0
                && self
                    .db
                    .entries
                    .iter()
                    .chain([&self.db.draft])
                    .any(|e| e.uses(p, &self.db.items(p)[i].name))
        });
        let mut close = false;
        let mut save = false;
        let mut remove = false;
        let response = Modal::new(Id::new("editor")).show(ctx, |ui| {
            ui.set_width(410.);
            let noun = if self.page == 0 {
                "time"
            } else if p {
                "project"
            } else {
                "tag"
            };
            ui.heading(format!(
                "{} {noun}",
                if ed.index.is_some() { "Edit" } else { "Add" }
            ));
            if self.page == 0 {
                field(ui, "Description", &mut ed.entry.text);
                ui.horizontal(|ui| {
                    let prev = ed.entry.project.clone();
                    project(ui, &mut ed.entry, &self.db.projects);
                    if prev != ed.entry.project {
                        ed.amount = price(ed.entry.rate)
                    }
                    tags(ui, &mut ed.entry, &self.db.tags);
                });
                field(ui, "New tags, separated by commas", &mut ed.new_tags);
                field(ui, "Start (YYYY-MM-DD HH:MM:SS)", &mut ed.start);
                field(ui, "Duration (HH:MM:SS)", &mut ed.length);
                ui.checkbox(&mut ed.entry.bill, "Billable");
            } else {
                field(ui, "Name", &mut ed.item.name);
                if p {
                    ui.horizontal(|ui| {
                        caption(ui, "Project color");
                        ui.color_edit_button_srgb(&mut ed.item.color);
                    });
                }
                if used {
                    caption(ui, "In use. Remove from entries and timer before deleting.")
                }
            }
            if p || self.page == 0 {
                field(
                    ui,
                    &format!("Hourly rate ({})", self.db.currency),
                    &mut ed.amount,
                );
                if p {
                    caption(ui, "Rate changes apply to future entries.")
                } else if let (Some(seconds), Some(rate)) =
                    (parse_time(&ed.length), rate(&ed.amount))
                {
                    ed.entry.seconds = seconds;
                    ed.entry.rate = rate;
                    ui.strong(format!(
                        "Total: {} {}",
                        self.db.currency,
                        price(ed.entry.amount())
                    ));
                }
            }
            if !ed.error.is_empty() {
                ui.label(
                    RichText::new(&ed.error)
                        .color(ERROR)
                        .background_color(ERROR_BG),
                );
            }
            ui.horizontal(|ui| {
                if ed.index.is_some()
                    && !used
                    && action(
                        ui,
                        if ed.delete {
                            "Confirm delete"
                        } else {
                            "Delete"
                        },
                        ERROR,
                    )
                {
                    remove = ed.delete;
                    ed.delete = true;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    save = action(ui, "Save", PRIMARY);
                    close = ui.button("Cancel").clicked();
                });
            });
        });
        if remove {
            let i = ed.index.unwrap();
            if self.page == 0 {
                self.db.entries.remove(i);
            } else if p {
                self.db.projects.remove(i);
            } else {
                self.db.tags.remove(i);
            }
            self.filter = Filter::default();
            self.dirty = true;
            return;
        }
        if save {
            match self.commit(&mut ed) {
                Ok(()) => {
                    self.dirty = true;
                    return;
                }
                Err(msg) => ed.error = msg.into(),
            }
        }
        if !close && !response.should_close() {
            self.edit = Some(ed)
        }
    }
    fn commit(&mut self, ed: &mut Editor) -> Result<(), &'static str> {
        let cents = rate(&ed.amount).ok_or("Enter a nonnegative rate with up to two decimals.")?;
        if self.page == 0 {
            let e = &mut ed.entry;
            e.start = NaiveDateTime::parse_from_str(&ed.start, "%Y-%m-%d %H:%M:%S")
                .or_else(|_| NaiveDateTime::parse_from_str(&ed.start, "%Y-%m-%d %H:%M"))
                .map_err(|_| "Check the start date and time.")?;
            e.seconds =
                parse_time(&ed.length).ok_or("Use hours:minutes:seconds greater than zero.")?;
            e.rate = cents;
            for name in ed
                .new_tags
                .split(',')
                .map(str::trim)
                .filter(|n| !n.is_empty())
            {
                let tag = if let Some(t) = self
                    .db
                    .tags
                    .iter()
                    .find(|t| t.name.to_lowercase() == name.to_lowercase())
                {
                    t.name.clone()
                } else {
                    self.db.tags.push(Item {
                        name: name.into(),
                        ..Default::default()
                    });
                    name.into()
                };
                if !e.tags.contains(&tag) {
                    e.tags.push(tag)
                }
            }
            let i = ed.index.unwrap_or(self.db.entries.len());
            if ed.index.is_some() {
                self.db.entries[i] = e.clone()
            } else {
                self.db.entries.push(e.clone())
            }
            self.reveal(i);
        } else {
            let p = self.page == 2;
            ed.item.name = ed.item.name.trim().to_owned();
            if ed.item.name.is_empty()
                || self.db.items(p).iter().enumerate().any(|(i, x)| {
                    Some(i) != ed.index && x.name.to_lowercase() == ed.item.name.to_lowercase()
                })
            {
                return Err("Enter a unique name.");
            }
            ed.item.rate = cents;
            self.db.update(p, ed.index, ed.item.clone());
            self.filter = Filter::default();
        }
        Ok(())
    }
}

#[test]
fn screens_and_filters() {
    let path = PathBuf::from(format!("target/ui-{}.json", std::process::id()));
    let ctx = Context::default();
    let mut app = App {
        logo: setup(&ctx, icon()),
        db: Ledger::load(&path).unwrap(),
        path,
        _lock: fs::File::open("Cargo.toml").unwrap(),
        page: 0,
        week: None,
        filter: Filter::default(),
        edit: None,
        currency: "USD".into(),
        error: String::new(),
        dirty: false,
    };
    assert_eq!(ctx.style().visuals.window_fill, SURFACE);
    assert_eq!(app.logo.size(), [512, 512]);
    let show = |app: &mut App| {
        let out = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(965., 650.))),
                ..Default::default()
            },
            |ctx| app.draw(ctx),
        );
        assert!(!out.shapes.is_empty());
    };
    show(&mut app);
    assert!(ctx.fonts(|fonts| fonts.has_glyphs(&FontId::proportional(15.), "•▶◀■⏷")));
    app.page = 2;
    let mut editor = Editor::new(
        None,
        Item {
            name: "Editing".into(),
            rate: 7500,
            ..Default::default()
        },
        Entry::default(),
    );
    app.commit(&mut editor).unwrap();
    app.page = 0;
    let mut editor = Editor::new(
        None,
        Item::default(),
        Entry {
            project: "Editing".into(),
            bill: true,
            rate: 7500,
            start: Local::now().naive_local(),
            seconds: 1800,
            ..Default::default()
        },
    );
    editor.new_tags = "Audio, Client".into();
    app.commit(&mut editor).unwrap();
    app.filter.tag = "Audio".into();
    assert_eq!(app.db.totals(&app.visible()), (1800, 1800, 3750));
    for page in 0..5 {
        app.page = page;
        show(&mut app)
    }
    app.page = 0;
    app.edit = Some(editor);
    show(&mut app);
    app.filter.billing = 2;
    assert!(app.visible().is_empty());

    // Menu bar commands also run when the tracker is off screen.
    app.page = 4;
    app.edit = None;
    app.db.draft.text = "Review".into();
    app.db.draft.bill = true;
    app.toggle_timer(1_700_000_000);
    show(&mut app);
    let saved = Ledger::load(&app.path).unwrap();
    assert_eq!(saved.running, Some(1_700_000_000));
    assert_eq!(saved.draft.text, "Review");
    app.toggle_timer(1_700_000_060);
    show(&mut app);
    let saved = Ledger::load(&app.path).unwrap();
    fs::remove_file(&app.path).unwrap();
    assert!(saved.running.is_none());
    assert_eq!(saved.entries.len(), 2);
    assert_eq!(saved.entries[1].text, "Review");
    assert_eq!(saved.entries[1].seconds, 60);
    assert!(app.visible().contains(&1));
}
