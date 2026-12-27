use chrono::Local;
use eframe::egui::{Context, ViewportCommand};
use objc2::{AnyThread, DefinedClass, MainThreadOnly, define_class, msg_send, rc::Retained, sel};
use objc2_app_kit::{
    NSApplication, NSImage, NSMenu, NSMenuItem, NSSquareStatusItemLength, NSStatusBar, NSStatusItem,
};
use objc2_foundation::{MainThreadMarker, NSData, NSObject, NSSize, ns_string};
use std::cell::Cell;

struct Actions {
    ctx: Context,
    toggle: Cell<Option<i64>>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements. AppKit sends both actions on the main thread.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Actions]
    struct TeaMenuTarget;

    impl TeaMenuTarget {
        #[unsafe(method(toggleTimer:))]
        fn toggle_timer(&self, _: &NSMenuItem) {
            let actions = self.ivars();
            actions.toggle.set(Some(Local::now().timestamp()));
            actions.ctx.request_repaint();
        }

        #[unsafe(method(openTea:))]
        fn open_tea(&self, _: &NSMenuItem) {
            self.open_window();
        }
    }
);

impl TeaMenuTarget {
    fn open_window(&self) {
        let app = NSApplication::sharedApplication(self.mtm());
        if app.isHidden() {
            app.unhide(None);
        }
        let ctx = &self.ivars().ctx;
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }
}

pub struct MenuBar {
    status: Retained<NSStatusItem>,
    timer: Retained<NSMenuItem>,
    target: Retained<TeaMenuTarget>,
    running: Option<bool>,
}

impl MenuBar {
    pub fn new(ctx: &Context) -> Self {
        let mtm = MainThreadMarker::new().expect("Tea must run on the main thread");
        let target = TeaMenuTarget::alloc(mtm).set_ivars(Actions {
            ctx: ctx.clone(),
            toggle: Cell::new(None),
        });
        // SAFETY: NSObject's init takes no arguments.
        let target: Retained<TeaMenuTarget> = unsafe { msg_send![super(target), init] };
        let menu = NSMenu::new(mtm);
        // SAFETY: Both selectors match the methods above. Menu items hold weak references
        // to their target, so MenuBar keeps it alive for the lifetime of the status item.
        let timer = unsafe {
            let timer = menu.addItemWithTitle_action_keyEquivalent(
                ns_string!("Start Timer"),
                Some(sel!(toggleTimer:)),
                ns_string!(""),
            );
            timer.setTarget(Some(&target));
            menu.addItem(&NSMenuItem::separatorItem(mtm));
            let open = menu.addItemWithTitle_action_keyEquivalent(
                ns_string!("Open Tea"),
                Some(sel!(openTea:)),
                ns_string!(""),
            );
            open.setTarget(Some(&target));
            timer
        };
        let status = NSStatusBar::systemStatusBar().statusItemWithLength(NSSquareStatusItemLength);
        status.setMenu(Some(&menu));
        Self {
            status,
            timer,
            target,
            running: None,
        }
    }

    pub fn take_toggle(&self) -> Option<i64> {
        self.target.ivars().toggle.take()
    }

    pub fn open_window(&self) {
        self.target.open_window();
    }

    pub fn set_running(&mut self, running: bool) {
        if self.running == Some(running) {
            return;
        }
        self.running = Some(running);
        let (title, description, png): (_, _, &[u8]) = if running {
            (
                ns_string!("Stop Timer"),
                ns_string!("Tea: timer running"),
                include_bytes!(concat!(env!("OUT_DIR"), "/recording.png")),
            )
        } else {
            (
                ns_string!("Start Timer"),
                ns_string!("Tea: timer stopped"),
                include_bytes!(concat!(env!("OUT_DIR"), "/icon.png")),
            )
        };
        self.timer.setTitle(title);
        if let Some(button) = self.status.button(self.target.mtm()) {
            let image = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(png))
                .expect("Invalid Tea icon");
            image.setSize(NSSize::new(18., 18.));
            image.setAccessibilityDescription(Some(description));
            button.setImage(Some(&image));
            button.setToolTip(Some(description));
        }
    }
}
