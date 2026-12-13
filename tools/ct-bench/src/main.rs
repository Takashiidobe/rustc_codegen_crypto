#[cfg(test)]
#[path = "../../../src/forms.rs"]
mod forms;
mod kernels;
mod stats;

#[cfg(not(all(target_arch = "x86_64", target_os = "linux")))]
compile_error!("ct-bench requires x86-64 Linux");

use kernels::{Case, LENGTH, cases};
use serde_json::{Value, json};
use std::{env, fs, io};

const USAGE: &str = "ct-bench [--cpu N] [--samples N] [--seed N] [--filter NAME] [--swap] [--json]
Samples are pairs per case, a multiple of 100 (minimum 2000, default 100000).
The filter matches a case name substring. All controls always run.";

fn pin(cpu: Option<usize>) -> io::Result<usize> {
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        let size = size_of_val(&set);
        if libc::sched_getaffinity(0, size, &mut set) != 0 {
            return Err(io::Error::last_os_error());
        }
        let mut allowed = (0..libc::CPU_SETSIZE as usize).filter(|&i| libc::CPU_ISSET(i, &set));
        let cpu = match cpu {
            None => allowed.next(),
            Some(id) => allowed.find(|&i| i == id),
        }
        .ok_or_else(|| io::Error::other("CPU is outside the process affinity mask"))?;
        libc::CPU_ZERO(&mut set);
        libc::CPU_SET(cpu, &mut set);
        if libc::sched_setaffinity(0, size, &set) != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(cpu)
    }
}

fn host(cpu: usize) -> Result<Value, String> {
    let info = fs::read_to_string("/proc/cpuinfo").map_err(|e| e.to_string())?;
    let fields = |s: &str| -> std::collections::HashMap<String, String> {
        s.lines()
            .filter_map(|l| l.split_once(':'))
            .map(|(k, v)| (k.trim().into(), v.trim().into()))
            .collect()
    };
    let id = cpu.to_string();
    let entry = info
        .split("\n\n")
        .map(fields)
        .find(|m| m.get("processor") == Some(&id))
        .ok_or("CPU metadata unavailable")?;
    let get = |key: &str| entry.get(key).map(String::as_str).unwrap_or("unknown");
    let has = |flag: &str| get("flags").split_whitespace().any(|s| s == flag);
    if !has("rdtscp") || !has("constant_tsc") {
        return Err("requires rdtscp and constant_tsc".into());
    }
    let read = |path: &str| {
        fs::read_to_string(format!("/sys/devices/system/cpu/cpu{cpu}/{path}"))
            .ok()
            .map(|v| v.trim().to_owned())
    };
    Ok(json!({
        "cpu": cpu, "model_name":get("model name"), "vendor":get("vendor_id"),
        "family": get("cpu family"), "model": get("model"), "stepping":get("stepping"),
        "microcode":get("microcode"), "hypervisor":has("hypervisor"),
        "siblings":read("topology/thread_siblings_list"), "governor":read("cpufreq/scaling_governor"),
        "kernel":fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default().trim()
    }))
}

fn measure(case: &Case, samples: usize, mut seed: u64) -> Vec<(u64, u64)> {
    let mut pairs = vec![(0, 0); samples];
    let inputs = [case.a, case.b];
    let call = |(x, y)| unsafe { (case.kernel)(x, y).ticks };
    for i in 0..2000 {
        call(inputs[i % 2]);
    }
    for pair in &mut pairs {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let order = (seed & 1) as usize;
        let first = call(inputs[order]);
        let second = call(inputs[1 - order]);
        *pair = if order == 0 {
            (first, second)
        } else {
            (second, first)
        };
    }
    pairs
}

fn run() -> Result<(), String> {
    let mut cpu = None;
    let mut samples: usize = 100_000;
    let mut seed: u64 = 12345;
    let mut filter = String::new();
    let mut as_json = false;
    let mut swap = false;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("missing value for {arg}"))
        };
        match arg.as_str() {
            "--samples" => samples = value()?.parse().map_err(|_| "invalid sample count")?,
            "--cpu" => cpu = Some(value()?.parse().map_err(|_| "invalid CPU")?),
            "--filter" => filter = value()?,
            "--seed" => seed = value()?.parse().map_err(|_| "invalid seed")?,
            "--swap" => swap = true,
            "--json" => as_json = true,
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => return Err(format!("unknown option {arg}\n{USAGE}")),
        }
    }
    if !(2000..=10_000_000).contains(&samples) || !samples.is_multiple_of(stats::BLOCK) || seed == 0
    {
        return Err("use 2000..10000000 pairs in multiples of 100 and a nonzero seed".into());
    }
    if !cases().any(|c| c.name.contains(&filter)) {
        return Err("no matching cases".into());
    }
    let cpu = pin(cpu).map_err(|e| e.to_string())?;
    let host = host(cpu)?;
    if !as_json {
        println!(
            "{} CPU {cpu}, microcode {}, {samples} pairs/case, seed {seed}, chain {LENGTH}, swap {swap}",
            host["model_name"].as_str().unwrap(),
            host["microcode"].as_str().unwrap()
        );
        println!(
            "{:20} {:>10} {:>10} {:>11} {:>9}  status",
            "case", "A ticks", "B ticks", "A-B ticks", "paired t"
        );
    }
    let mut results = vec![];
    let mut valid = true;
    for mut case in cases().filter(|c| c.name.starts_with("control.") || c.name.contains(&filter)) {
        if swap && !case.name.starts_with("control.") {
            std::mem::swap(&mut case.a, &mut case.b);
        }
        let mut row =
            json!({"case":case.name,"code":case.code,"feature":case.feature,"a":case.a,"b":case.b});
        if !case.supported() {
            row["status"] = json!("unsupported");
            if !as_json {
                println!("{:20} unsupported ({})", case.name, case.feature);
            }
        } else {
            let pairs = measure(&case, samples, seed);
            let e = stats::estimate(&pairs);
            let status = match case.name {
                "control.same" | "control.fixed" if e.t.is_some() && !e.signal() => "ok",
                "control.skip" if e.signal() && e.a < e.b => "ok",
                name if name.starts_with("control.") => {
                    valid = false;
                    "control-failed"
                }
                _ if !valid => "invalid-run",
                _ if e.t.is_none() => "inconclusive",
                _ if e.signal() => "investigate",
                _ => "no-signal",
            };
            let delta = e.a - e.b;
            row["status"] = json!(status);
            row["ticks_a"] = json!(e.a);
            row["ticks_b"] = json!(e.b);
            row["delta_ticks"] = json!(delta);
            row["paired_t"] = json!(e.t);
            if !as_json {
                let t =
                    e.t.map(|t| format!("{t:.2}"))
                        .unwrap_or_else(|| "n/a".into());
                println!(
                    "{:20} {:10.3} {:10.3} {delta:11.3} {t:>9}  {status}",
                    case.name, e.a, e.b
                );
            }
        }
        results.push(row);
    }
    if as_json {
        let report = json!({
            "schema": 1, "swapped": swap, "host": host, "pairs": samples, "seed": seed,
            "chain_length": LENGTH, "block_size": stats::BLOCK, "threshold": stats::THRESHOLD,
            "controls_ok": valid, "results": results
        });
        println!("{}", serde_json::to_string_pretty(&report).unwrap());
    }
    if !valid {
        return Err("controls failed, discard this run".into());
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
