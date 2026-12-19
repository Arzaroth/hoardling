use super::*;
use std::time::{Duration, Instant};

const ACCOUNT: &str = "<meta charset=utf-8><pre>Compte courant N° ****1234
Solde : 1 234,50 €
05/03/2026 CAFE −4,50 €</pre>";

fn wait_until(ready: impl Fn() -> bool) {
    let start = Instant::now();
    while !ready() {
        assert!(
            start.elapsed() < Duration::from_secs(12),
            "WebKit timed out"
        );
        gtk::glib::MainContext::default().iteration(false);
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn open_fixture(page: &WebView) {
    page.load_html(ACCOUNT, Some(START));
}

#[test]
fn private_session() {
    gtk::init().unwrap();
    let ui = build(true, open_fixture);
    let (window, button, balance, status) = &ui.controls;
    assert!(ui.view.is_ephemeral());
    assert!(!button.is_sensitive());
    let load = |html: &str| {
        ui.view.load_html(html, Some(START));
        wait_until(|| !ui.view.is_loading() && button.is_sensitive());
    };
    let click = |message: &str| {
        button.emit_clicked();
        wait_until(|| status.text().starts_with(message));
    };
    button.emit_clicked();
    assert_eq!(status.text(), OPEN);
    ui.view
        .emit_by_name::<()>("load-changed", &[&LoadEvent::Redirected]);
    assert_eq!(status.text(), BLOCKED);
    assert!(!ui.view.is_visible());
    ui.view
        .emit_by_name::<()>("load-changed", &[&LoadEvent::Started]);
    let error = gtk::glib::Error::new(gtk::glib::FileError::Failed, "private details");
    ui.view
        .emit_by_name::<bool>("load-failed", &[&LoadEvent::Started, &START, &error]);
    ui.view
        .emit_by_name::<()>("load-changed", &[&LoadEvent::Finished]);
    assert_eq!(status.text(), FAILED);
    assert!(!button.is_sensitive());

    load("<input type='password'>");
    assert!(ui.view.is_visible());
    click("Expected a euro");
    balance.set_text("0");
    click("Cannot read");
    load("<p>Connexion</p>");
    click("Select one");
    load(ACCOUNT);
    click("The displayed balance differs");
    balance.set_text("1234,50");
    button.emit_clicked();
    ui.view
        .emit_by_name::<()>("load-changed", &[&LoadEvent::Started]);
    let done = Rc::new(Cell::new(false));
    let finished = done.clone();
    ui.view.evaluate_javascript(
        "true",
        Some("hoardling.visible"),
        None,
        None::<&webkit2gtk::gio::Cancellable>,
        move |_| finished.set(true),
    );
    wait_until(|| done.get());
    assert_eq!(button.label().unwrap(), "Read account");
    assert!(!button.is_sensitive());
    load(ACCOUNT);
    click("First read accepted");
    wait_until(|| button.is_sensitive());
    assert!(balance.text().is_empty());
    assert!(!balance.is_sensitive());
    load(&ACCOUNT.replace("1234", "2222"));
    click("Account changed");
    assert!(!ui.success.get());
    load(ACCOUNT);
    click("Both reads agree");
    assert!(ui.success.get());
    assert!(!button.is_sensitive());
    ui.view.load_uri("https://example.invalid/");
    wait_until(|| status.text() == BLOCKED);
    window.close();
    wait_until(|| !window.is_visible());

    let exit = run(false, |view| {
        let window = view.toplevel().unwrap().downcast::<gtk::Window>().unwrap();
        gtk::glib::idle_add_local_once(move || window.close());
    });
    assert_eq!(exit, ExitCode::FAILURE);
}
