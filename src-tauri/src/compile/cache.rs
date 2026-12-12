use std::time::Duration;

const TICK: Duration = Duration::from_secs(30);
const MAX_IDLE_TICKS: usize = 20;

pub fn spawn_eviction() -> std::io::Result<()> {
    std::thread::Builder::new()
        .name("typst-cache-eviction".to_string())
        .spawn(|| loop {
            std::thread::sleep(TICK);
            typst::comemo::evict(MAX_IDLE_TICKS);
        })
        .map(|_| ())
}
