//! Meters that answer slowly, or never.

use std::thread;
use std::time::Duration;

/// A meter in the house, asked by radio.
#[derive(Clone)]
pub struct Meter {
    pub name: String,
    pub value: u32,
    /// How long the answer takes.
    pub delay: Duration,
}

/// The four meters of a house: together they need a second.
pub fn house() -> Vec<Meter> {
    [
        ("kitchen", 1204, 300),
        ("bath", 87, 100),
        ("garage", 540, 200),
        ("cellar", 2310, 400),
    ]
    .map(|(name, value, millis)| Meter {
        name: name.to_string(),
        value,
        delay: Duration::from_millis(millis),
    })
    .to_vec()
}

/// A meter with an empty battery.
pub fn silent() -> Meter {
    Meter {
        name: "garden".to_string(),
        value: 0,
        delay: Duration::from_hours(1),
    }
}

/// A whole district: `count` meters that need 200 milliseconds each.
pub fn district(count: u32) -> Vec<Meter> {
    (0..count)
        .map(|number| Meter {
            name: format!("meter {number}"),
            value: number,
            delay: Duration::from_millis(200),
        })
        .collect()
}

/// Ask a meter and wait for the answer. The thread can do nothing else meanwhile.
pub fn ask(meter: &Meter) -> u32 {
    thread::sleep(meter.delay);
    meter.value
}

/// Ask a meter. While the answer is on its way, the thread is free for other tasks.
pub async fn ask_async(meter: &Meter) -> u32 {
    tokio::time::sleep(meter.delay).await;
    meter.value
}
