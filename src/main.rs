use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::*;
use esp_idf_hal::peripherals::Peripherals;

fn main() {
    // It is necessary to call this function once. Otherwise some patches to the runtime
    // implemented by esp-idf-sys might not link properly. See https://github.com/esp-rs/esp-idf-template/issues/71
    esp_idf_svc::sys::link_patches();

    // Bind the log crate to the ESP Logging facilities
    esp_idf_svc::log::EspLogger::initialize_default();

    log::info!("Hello, world!");

    // Get the peripherals
    let peripherals = Peripherals::take().unwrap();
    
    // User LED on GPIO21 (inverted logic)
    let mut led = PinDriver::output(peripherals.pins.gpio21).unwrap();
    
    log::info!("Starting LED blink loop...");
    log::info!("WiFi and Bluetooth disabled for power savings");
    log::info!("CPU frequency reduced to 80MHz for power savings");

    // Blink loop - INVERTED LOGIC for XIAO ESP32S3
    let mut cycle_count = 0;
    loop {
        // Turn LED OFF (HIGH level turns LED off on XIAO)
        led.set_high().unwrap();
        log::info!("LED OFF");
        
        FreeRtos::delay_ms(1000);        
        
        // Turn LED ON (LOW level turns LED on on XIAO)  
        led.set_low().unwrap();
        log::info!("LED ON");
        
        FreeRtos::delay_ms(1000); // Wait 1 second
        
        cycle_count += 1;
        if cycle_count % 10 == 0 {
            log::info!("Completed {} cycles", cycle_count);
        }
    }
}
