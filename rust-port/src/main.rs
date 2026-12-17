use std::net::Ipv4Addr;

fn render_status(ip: Option<Ipv4Addr>) -> String {
    let status = match ip {
        Some(ip) if !ip.is_unspecified() => format!("Ethernet connected: {ip}"),
        _ => "Waiting for Ethernet / DHCP".to_owned(),
    };
    format!(
        "<!doctype html><html lang='en'><meta charset='utf-8'>\
         <meta name='viewport' content='width=device-width,initial-scale=1'>\
         <title>Garage PoE bench</title><h1>Garage PoE bench</h1>\
         <p>{status}</p><p>Bench only. HomeKit and door outputs are disabled.</p></html>"
    )
}

#[cfg(target_os = "espidf")]
fn main() -> anyhow::Result<()> {
    use embedded_svc::{http::Method, io::Write as _};
    use esp_idf_svc::{
        eth::{BlockingEth, EspEth, EthDriver, SpiEthChipset},
        eventloop::EspSystemEventLoop,
        hal::{
            prelude::{Peripherals, *},
            spi::{config::DriverConfig, SpiDriver},
        },
        http::server::{Configuration, EspHttpServer},
        sys::{esp, esp_mac_type_t_ESP_MAC_ETH, esp_read_mac, link_patches},
    };
    use std::{
        sync::{Arc, Mutex},
        thread,
        time::Duration,
    };

    link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    let peripherals = Peripherals::take()?;
    let sysloop = EspSystemEventLoop::take()?;
    let pins = peripherals.pins;
    // Waveshare ESP32-S3-ETH / POE-ETH-M, not the 8DI/8DO variant.
    let spi = SpiDriver::new(
        peripherals.spi2,
        pins.gpio13,       // SCLK
        pins.gpio11,       // MOSI
        Some(pins.gpio12), // MISO
        &DriverConfig::new(),
    )?;
    let mut mac = [0u8; 6];
    // ESP-IDF writes precisely one ETH MAC address (six bytes).
    esp!(unsafe { esp_read_mac(mac.as_mut_ptr(), esp_mac_type_t_ESP_MAC_ETH) })?;
    let driver = EthDriver::new_spi(
        spi,
        pins.gpio10,       // INT
        Some(pins.gpio14), // CS
        Some(pins.gpio9),  // RST
        SpiEthChipset::W5500,
        16.MHz().into(),
        Some(&mac),
        None,
        sysloop.clone(),
    )?;
    let mut eth = BlockingEth::wrap(EspEth::wrap(driver)?, sysloop)?;
    eth.start()?;

    let ip = Arc::new(Mutex::new(None));
    let page_ip = Arc::clone(&ip);
    let mut server = EspHttpServer::new(&Configuration::default())?;
    server.fn_handler("/", Method::Get, move |req| {
        let ip = page_ip.lock().ok().and_then(|value| *value);
        req.into_response(
            200,
            Some("OK"),
            &[
                ("Content-Type", "text/html; charset=utf-8"),
                ("Cache-Control", "no-store"),
                ("X-Content-Type-Options", "nosniff"),
            ],
        )?
        .write_all(render_status(ip).as_bytes())
        .map(|_| ())
    })?;
    log::info!("Bench only: Wi-Fi, HomeKit and garage outputs are disabled");
    let mut previous = None;
    loop {
        let next = if eth.is_connected().unwrap_or(false) {
            eth.eth()
                .netif()
                .get_ip_info()
                .ok()
                .map(|info| info.ip)
                .filter(|ip| !ip.is_unspecified())
        } else {
            None
        };
        if next != previous {
            if let Ok(mut current) = ip.lock() {
                *current = next;
            }
            if let Some(address) = next {
                log::info!("Open http://{address}/ for bench status");
            } else {
                log::info!("Ethernet link / DHCP address lost");
            }
            previous = next;
        }
        thread::sleep(Duration::from_millis(500));
    }
}

#[cfg(not(target_os = "espidf"))]
fn main() {
    println!("{}", render_status(None));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_dhcp_address() {
        assert!(render_status(Some(Ipv4Addr::new(192, 0, 2, 15))).contains("192.0.2.15"));
    }

    #[test]
    fn unspecified_address_is_not_connected() {
        assert!(render_status(Some(Ipv4Addr::UNSPECIFIED)).contains("Waiting for Ethernet"));
        assert!(render_status(None).contains("Waiting for Ethernet"));
    }

    #[test]
    fn page_never_advertises_control() {
        let html = render_status(None);
        assert!(html.contains("door outputs are disabled"));
        assert!(!html.contains("<form"));
    }
}
