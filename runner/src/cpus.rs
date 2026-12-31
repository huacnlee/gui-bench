//! The CPUs of a run. A host with two kinds of cores runs the same program at two speeds, and the
//! scheduler decides which one a launch gets. `--cpus` keeps the runner, its compositor and every
//! app on the same cores.

use std::fmt;
use std::str::FromStr;

use anyhow::{Context, bail};
use rustix::thread::{CpuSet, sched_getaffinity, sched_setaffinity};

/// A set of CPUs, written as Linux writes it: `0-7` or `0,2,4-6`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cpus(CpuSet);

impl Cpus {
    /// Returns the CPUs the calling thread may use.
    pub fn current() -> anyhow::Result<Self> {
        Ok(Self(sched_getaffinity(None).context("read the CPU set")?))
    }

    /// Restricts the calling thread to these CPUs. Threads and processes it starts later inherit
    /// them, so call it before the first one starts.
    pub fn pin(self) -> anyhow::Result<()> {
        sched_setaffinity(None, &self.0).with_context(|| format!("run on CPUs {self}"))?;
        // The kernel drops CPUs that are offline or outside the cgroup without an error.
        let got = Self::current()?;
        if got != self {
            bail!("CPUs {self} are not all available, only {got}");
        }
        Ok(())
    }
}

impl FromStr for Cpus {
    type Err = anyhow::Error;

    fn from_str(list: &str) -> anyhow::Result<Self> {
        let mut set = CpuSet::new();
        for part in list.split(',') {
            let (first, last) = part.split_once('-').unwrap_or((part, part));
            let cpu = |text: &str| {
                text.trim()
                    .parse::<usize>()
                    .with_context(|| format!("`{part}` is not a CPU or a range such as 0-7"))
            };
            let (first, last) = (cpu(first)?, cpu(last)?);
            if first > last || last >= CpuSet::MAX_CPU {
                bail!("`{part}` is not a range of CPUs");
            }
            (first..=last).for_each(|cpu| set.set(cpu));
        }
        Ok(Self(set))
    }
}

impl fmt::Display for Cpus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let has = |cpu: usize| cpu < CpuSet::MAX_CPU && self.0.is_set(cpu);
        let mut separator = "";
        let mut cpu = 0;
        while cpu < CpuSet::MAX_CPU {
            if !has(cpu) {
                cpu += 1;
                continue;
            }
            let first = cpu;
            while has(cpu + 1) {
                cpu += 1;
            }
            write!(f, "{separator}{first}")?;
            if cpu > first {
                write!(f, "-{cpu}")?;
            }
            separator = ",";
            cpu += 1;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_read_and_write_as_linux_writes_them() {
        for (text, want) in [
            ("0-7", "0-7"),
            ("3", "3"),
            ("0,2,4-6", "0,2,4-6"),
            ("6,4,5,0", "0,4-6"),
            ("0-3,2-5", "0-5"),
            ("1022-1023", "1022-1023"),
        ] {
            assert_eq!(text.parse::<Cpus>().unwrap().to_string(), want);
        }
        for wrong in ["", "a", "7-0", "0-", "-1", "0,,1", "1024"] {
            assert!(wrong.parse::<Cpus>().is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_pin_reaches_threads_that_start_later() {
        // In a thread of its own, since the pin stays.
        std::thread::spawn(|| {
            let all = Cpus::current().unwrap().to_string();
            let first = all.split([',', '-']).next().unwrap();
            first.parse::<Cpus>().unwrap().pin().unwrap();
            let child = std::thread::spawn(Cpus::current).join().unwrap().unwrap();
            assert_eq!(child.to_string(), first);
        })
        .join()
        .unwrap();
    }
}
