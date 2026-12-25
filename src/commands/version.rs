use crate::utils::{print, version};

pub fn run() {
    print::plain(version::APP_VERSION);
}
