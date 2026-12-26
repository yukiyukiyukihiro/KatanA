use std::path::Path;
use std::time::Instant;

pub(super) struct HelperMarker;
impl HelperMarker {
    pub(super) fn wait(path: &Path, expected: &str, deadline: Instant) {
        loop {
            match std::fs::read_to_string(path) {
                Ok(text) if text == expected => return,
                Ok(_) => (),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
                Err(error) => panic!("cannot read helper marker: {error}"),
            }
            assert!(Instant::now() < deadline, "helper did not write {expected}");
            std::thread::yield_now();
        }
    }
}
