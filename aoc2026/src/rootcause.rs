pub use rootcause::prelude::*;
use std::sync::OnceLock;

static ROOTCAUSE_INIT: OnceLock<()> = OnceLock::new();

pub fn init_rootcause() {
    ROOTCAUSE_INIT.get_or_init(|| {
        rootcause::hooks::Hooks::new()
            .report_creation_hook(rootcause_backtrace::BacktraceCollector::new_from_env())
            .install()
            .expect("Backtrace hook should be installed without any error");
    });
}
