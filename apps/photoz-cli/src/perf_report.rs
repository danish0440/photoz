//! `photoz-cli perf-report`: the performance report without a window
//! ([`photoz_engine::perf_report`]).

use std::cell::RefCell;
use std::io::Write;

use photoz_engine::perf_report::{self, workloads};

use crate::Result;
use crate::args::PerfReportArgs;
use crate::output::{JsonStyle, print_json};

/// Names each workload on standard error as it starts.
struct Progress<'a>(RefCell<&'a mut dyn Write>);

impl workloads::Watch for Progress<'_> {
    fn step(&self, done: usize, total: usize, name: &str) {
        if !name.is_empty() {
            let _ = writeln!(self.0.borrow_mut(), "[{done}/{total}] {name}");
        }
    }

    fn cancelled(&self) -> bool {
        false
    }
}

pub(crate) fn perf_report(a: &PerfReportArgs, out: &mut dyn Write, err: &mut dyn Write) -> Result {
    let options = if a.quick { workloads::Options::quick() } else { workloads::Options::default() };
    let report = perf_report::run(&photoz_engine::Session::new(), &options, &Progress(RefCell::new(err)))?;
    match &a.out {
        Some(path) => Ok(photoz_format::atomic_write(path, serde_json::to_string_pretty(&report)?.as_bytes())?),
        None => print_json(out, &report, JsonStyle::Pretty),
    }
}
