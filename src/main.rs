use gtk4 as gtk;
use gtk::prelude::*;
use zbus::{dbus_proxy, Connection};
use futures_util::StreamExt;
use glib::clone;

// UPower DBus interfeysi uchun proxy yaratamiz
#[dbus_proxy(
    interface = "org.freedesktop.UPower.Device",
    default_service = "org.freedesktop.UPower",
    // Mana bu yerga BAT1 ni qo'shamiz:
    default_path = "/org/freedesktop/UPower/devices/battery_BAT1"
)]
trait Battery {
    #[dbus_proxy(property)]
    fn percentage(&self) -> zbus::Result<f64>;

    #[dbus_proxy(property)]
    fn state(&self) -> zbus::Result<u32>;
}

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("com.example.BatteryMonitor")
        .build();

    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &gtk::Application) {
    let label = gtk::Label::new(Some("Batareya holati yuklanmoqda..."));
    label.set_margin_top(20);
    label.set_margin_bottom(20);

    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Rust Battery Monitor")
        .default_width(300)
        .default_height(100)
        .child(&label)
        .build();

    // Async vazifani GTK main loop ichida ishga tushiramiz
    glib::spawn_future_local(clone!(@weak label => async move {
        let connection = Connection::system().await.unwrap();
        let proxy = BatteryProxy::new(&connection).await.unwrap();

        // 1. Dastur ochilganda birinchi marta ma'lumotni olamiz
        update_label(&proxy, &label).await;

        // 2. Tizimdan keladigan o'zgarishlarni (PropertiesChanged) eshitamiz
        // Bu joyda polling yo'q, faqat signal kelganda ishlaydi
        let mut stream = proxy.receive_percentage_changed().await;
        let mut state_stream = proxy.receive_state_changed().await;

        loop {
            tokio::select! {
                _ = stream.next() => {
                    update_label(&proxy, &label).await;
                }
                _ = state_stream.next() => {
                    update_label(&proxy, &label).await;
                }
            }
        }
    }));

    window.present();
}

async fn update_label(proxy: &BatteryProxy<'_>, label: &gtk::Label) {
    let p = proxy.percentage().await.unwrap_or(0.0);
    let s = proxy.state().await.unwrap_or(0);

    let state_str = match s {
        1 => "Zaryad olmoqda ⚡️",
        2 => "Zaryaddan uzilgan 🔋",
        3 => "Bo'sh 🪫",
        4 => "To'la ✅",
        _ => "Noma'lum",
    };

    label.set_text(&format!("{:.1}% | {}", p, state_str));
}
