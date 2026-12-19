#![forbid(unsafe_code)]

use gtk::prelude::*;
use hoardling::{START, Snapshot, cents, trusted};
use javascriptcore::ValueExt;
use std::{
    cell::{Cell, RefCell},
    process::ExitCode,
    rc::Rc,
};
use webkit2gtk::{
    LoadEvent, NavigationPolicyDecision, NavigationPolicyDecisionExt, PolicyDecisionExt,
    PolicyDecisionType, URIRequestExt, WebContext, WebContextExt, WebView, WebViewExt,
};

const HELP: &str = "Usage: ./probe --live fortuneo [--verify-balance]\nOpen a private WebKit window. Sign in with Fortuneo and select Solde et historique.\nUse Read account to compare the same current account across two page loads.";
const OPEN: &str = "Sign in with Fortuneo, then open Compte courant → Solde et historique.";
const BLOCKED: &str = "Navigation blocked. Only the Fortuneo customer site is allowed.";
const FAILED: &str =
    "Page load failed. Check connectivity and the certificate in your usual browser.";
const SCRIPT: &str = r#"(() => {
    if (location.origin !== "https://mabanque.fortuneo.fr" ||
        document.querySelector('input[type=password],input[autocomplete=one-time-code]')) return "";
    const text = document.body.innerText;
    return text.length <= 1000000 ? text : "";
})()"#;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let verify = match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["--live", "fortuneo"] => false,
        ["--live", "fortuneo", "--verify-balance"] => true,
        ["--help"] | ["-h"] => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("{HELP}");
            return ExitCode::from(2);
        }
    };
    if gtk::init().is_err() {
        eprintln!("Cannot open a graphical display. Run in a private desktop session.");
        return ExitCode::FAILURE;
    }
    run(verify, |page| page.load_uri(START))
}

fn run(verify: bool, open: fn(&WebView)) -> ExitCode {
    let ui = build(verify, open);
    open(&ui.view);
    gtk::main();
    ExitCode::from(u8::from(!ui.success.get()))
}

struct Ui {
    view: WebView,
    success: Rc<Cell<bool>>,
    #[cfg(test)]
    controls: (gtk::Window, gtk::Button, gtk::Entry, gtk::Label),
}

fn build(verify: bool, open: fn(&WebView)) -> Ui {
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("Hoardling  /  Fortuneo  ·  Private session");
    window.set_default_size(1120, 800);
    let frame = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    toolbar.set_border_width(12);
    let site = gtk::Label::new(Some("Hoardling   /   https://mabanque.fortuneo.fr"));
    let balance = gtk::Entry::new();
    balance.set_placeholder_text(Some("Expected EUR balance"));
    balance.set_visibility(false);
    balance.set_max_length(24);
    let capture = gtk::Button::with_label("Read account");
    capture.style_context().add_class("suggested-action");
    capture.set_sensitive(false);
    let status = gtk::Label::new(Some(OPEN));
    status.set_margin_bottom(10);
    status.set_line_wrap(true);
    toolbar.pack_start(&site, false, false, 0);
    toolbar.pack_end(&capture, false, false, 0);
    if verify {
        toolbar.pack_end(&balance, false, false, 0);
    }
    frame.pack_start(&toolbar, false, false, 0);
    frame.pack_start(&status, false, false, 0);
    let context = WebContext::new_ephemeral();
    context.set_sandbox_enabled(true);
    let view = WebView::with_context(&context);
    frame.pack_start(&view, true, true, 0);
    window.add(&frame);
    let success = Rc::new(Cell::new(false));
    let epoch = Rc::new(Cell::new(0_u64));

    view.connect_decide_policy({
        let status = status.clone();
        move |_, decision, kind| {
            if kind == PolicyDecisionType::Response {
                return false;
            }
            let allowed = kind == PolicyDecisionType::NavigationAction
                && decision
                    .downcast_ref::<NavigationPolicyDecision>()
                    .and_then(|d| d.navigation_action())
                    .and_then(|a| a.request())
                    .and_then(|r| r.uri())
                    .is_some_and(|uri| trusted(&uri));
            if !allowed {
                decision.ignore();
                status.set_text(BLOCKED);
            }
            !allowed
        }
    });
    let failed = Rc::new(Cell::new(false));
    view.connect_load_failed({
        let failed = failed.clone();
        let status = status.clone();
        move |_, _, _, _| {
            failed.set(true);
            status.set_text(FAILED);
            true
        }
    });
    view.connect_load_changed({
        let capture = capture.clone();
        let epoch = epoch.clone();
        let success = success.clone();
        let status = status.clone();
        move |page, event| {
            if event == LoadEvent::Started {
                failed.set(false);
                epoch.set(epoch.get() + 1);
                capture.set_sensitive(false);
            } else if matches!(event, LoadEvent::Redirected | LoadEvent::Committed) {
                let allowed = page.uri().is_some_and(|uri| trusted(&uri));
                page.set_visible(allowed);
                if !allowed {
                    failed.set(true);
                    page.stop_loading();
                    status.set_text(BLOCKED);
                }
            } else if event == LoadEvent::Finished {
                capture.set_sensitive(
                    !failed.get() && !success.get() && page.uri().is_some_and(|uri| trusted(&uri)),
                );
            }
        }
    });

    let reader = Rc::new(Reader {
        verify,
        open,
        status: status.clone(),
        balance: balance.clone(),
        success: success.clone(),
        first: RefCell::new(None),
    });
    let page = view.downgrade();
    capture.connect_clicked(move |button| {
        let Some(page) = page.upgrade() else { return };
        if !button.is_sensitive()
            || page.is_loading()
            || !page.uri().is_some_and(|uri| trusted(&uri))
        {
            return;
        }
        let expected = if reader.verify && reader.first.borrow().is_none() {
            match cents(&reader.balance.text()) {
                Ok(value) => Some(value),
                Err(message) => {
                    reader.status.set_text(message);
                    return;
                }
            }
        } else {
            None
        };
        button.set_sensitive(false);
        let button = button.clone();
        let reader = reader.clone();
        let epoch = epoch.clone();
        let current = epoch.get();
        let weak = page.downgrade();
        page.evaluate_javascript(
            SCRIPT,
            Some("hoardling.visible"),
            None,
            None::<&webkit2gtk::gio::Cancellable>,
            move |value| {
                if current != epoch.get() {
                    return;
                }
                let Some(page) = weak.upgrade() else { return };
                button.set_sensitive(true);
                let text = value.ok().map(|value| value.to_str()).unwrap_or_default();
                if let Err(message) = reader.accept(&page, &button, &text, expected) {
                    reader.status.set_text(message);
                }
            },
        );
    });
    window.connect_destroy(|_| {
        if gtk::main_level() > 0 {
            gtk::main_quit();
        }
    });
    window.show_all();
    Ui {
        view,
        success,
        #[cfg(test)]
        controls: (window, capture, balance, status),
    }
}

struct Reader {
    verify: bool,
    open: fn(&WebView),
    status: gtk::Label,
    balance: gtk::Entry,
    success: Rc<Cell<bool>>,
    first: RefCell<Option<Snapshot>>,
}

impl Reader {
    fn accept(
        &self,
        page: &WebView,
        button: &gtk::Button,
        text: &str,
        expected: Option<i64>,
    ) -> Result<(), hoardling::Failure> {
        if text.is_empty() {
            return Err("Cannot read this view. Finish signing in and open your current account.");
        }
        let snapshot = Snapshot::from_page(text, expected)?;
        let count = snapshot.count();
        let mut saved = self.first.borrow_mut();
        if let Some(previous) = saved.as_ref() {
            previous.compare(&snapshot)?;
            self.status.set_text(&format!(
                "Both reads agree on the balance and {count} recognized rows. Close to finish."
            ));
            self.success.set(true);
        } else {
            *saved = Some(snapshot);
            self.balance.set_text("");
            self.balance.set_sensitive(false);
            button.set_label("Compare account");
            self.status.set_text(&format!("First read accepted ({count} rows). Reopening Fortuneo. Select the same account and dates."));
            (self.open)(page);
        }
        button.set_sensitive(false);
        Ok(())
    }
}

#[cfg(test)]
mod browser_tests;
