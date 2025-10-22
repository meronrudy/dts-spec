#![deny(warnings)]
#![forbid(unsafe_code)]

use clap::{ArgAction, Parser, Subcommand};
use dts_io::{read_model, validate, write_events, write_rng, EventRow, RngRow};
use dts_io::schema::{DS_RULES, DS_SEQUENCE};
use hdf5::types::VarLenArray;
use std::process::ExitCode;
use dts_uec::{EdEngine, FixedDtEngine, EngineConfig, EngineMode};
use dts_uec::Engine;

#[derive(Parser, Debug)]
#[command(name = "dts", about = "DTS Dev CLI")]
struct Cli {
    #[command(subcommand)]
    cmd: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Validate HDF5 file against canonical schema subsets
    Validate { file: String },
    /// Print summaries from HDF5
    Print {
        file: String,
        #[arg(long, action = ArgAction::SetTrue)]
        model: bool,
        #[arg(long, action = ArgAction::SetTrue)]
        traces: bool,
        #[arg(long, action = ArgAction::SetTrue)]
        causal: bool,
        #[arg(long, action = ArgAction::SetTrue)]
        rng: bool,
        #[arg(long, action = ArgAction::SetTrue)]
        compile: bool,
    },
    /// Simulate a runtime and write /traces/{events,rng}
    Simulate {
        /// Output HDF5 file
        out: String,
        /// Engine: ed or fixed (default: ed)
        #[arg(long, default_value = "ed")]
        engine: String,
        /// Mode: parametric or sampled (default: parametric)
        #[arg(long, default_value = "parametric")]
        mode: String,
        /// Max events (default: 100)
        #[arg(long, default_value_t = 100usize)]
        max_events: usize,
        /// Δt step for fixed engine (seconds, default: 0.001)
        #[arg(long, default_value_t = 1e-3f64)]
        dt: f64,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.cmd {
        Command::Validate { file } => match validate(&file) {
            Ok(()) => {
                println!("OK: schema valid");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("Schema error: {e}");
                ExitCode::from(1)
            }
        },
        Command::Simulate { out, engine, mode, max_events, dt } => {
            // Build engine config
            let mode_enum = if mode.eq_ignore_ascii_case("sampled") {
                EngineMode::Sampled
            } else {
                EngineMode::Parametric
            };
            let cfg = EngineConfig { mode: mode_enum, max_events, dt };

            // Run selected engine
            let sim = if engine.eq_ignore_ascii_case("fixed") {
                let mut eng = FixedDtEngine::new();
                eng.run(cfg)
            } else {
                let mut eng = EdEngine::new();
                eng.run(cfg)
            };

            let out_res = match sim {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("simulate error: {e}");
                    return ExitCode::from(1);
                }
            };

            // Convert events to EventRow
            let ev_rows: Vec<EventRow> = out_res.events.iter().map(|e| EventRow {
                eid: e.id.0,
                loc_id: e.payload,
                t_obs_s: e.t,
                t_mu_s: e.t,
                t_sigma_s: 0.0,
                valid_time: 1u8,
                txn_time: 0u64,
                stream_id: 0u64,
            }).collect();

            if let Err(e) = write_events(&out, &ev_rows) {
                eprintln!("write_events error: {e}");
                return ExitCode::from(1);
            }

            // Convert RNG ledger to rows (include both create and call entries)
            let rng_rows: Vec<RngRow> = out_res.ledger.entries().iter().map(|x| RngRow {
                stream_id: x.stream_id.0,
                algorithm: match x.algorithm {
                    dts_uec::RngAlgorithm::Xoshiro256pp => "xoshiro256pp".to_string(),
                },
                seed64: x.seed64,
                call_index: x.call_index,
            }).collect();

            if let Err(e) = write_rng(&out, &rng_rows) {
                eprintln!("write_rng error: {e}");
                return ExitCode::from(1);
            }

            println!("Simulated {} events; wrote RNG {} rows to {}", ev_rows.len(), rng_rows.len(), out);
            ExitCode::SUCCESS
        }
        Command::Print { file, model, traces, causal, rng, compile } => {
            let mut printed = false;
            if model {
                match read_model(&file) {
                    Ok(m) => {
                        println!(
                            "Model: {} vertices, {} hyperedges",
                            m.vertices.len(),
                            m.edges.len()
                        );
                        printed = true;
                    }
                    Err(e) => eprintln!("Error reading model: {e}"),
                }
            }
            if traces {
                // Count /traces/events rows if present
                match hdf5::File::open(&file).and_then(|f| f.dataset("/traces/events")) {
                    Ok(ds) => {
                        let sz = ds.size();
                        println!("Events: {sz} rows");
                        printed = true;
                    }
                    Err(_) => eprintln!("No /traces/events dataset"),
                }
            }
            if causal {
                // /traces/causal: count rows and compute p_causal stats (mean/min/max)
                match hdf5::File::open(&file).and_then(|f| f.dataset("/traces/causal")) {
                    Ok(ds) => {
                        let sz = ds.size();
                        let rows: Vec<VarLenArray<f64>> = match ds.read_1d::<VarLenArray<f64>>() {
                            Ok(a) => a.to_vec(),
                            Err(_) => Vec::new(),
                        };
                        let mut cnt = 0usize;
                        let mut sum = 0.0f64;
                        let mut minv = f64::INFINITY;
                        let mut maxv = f64::NEG_INFINITY;
                        for r in &rows {
                            let s = r.as_slice();
                            if s.len() >= 9 {
                                let p = s[8];
                                cnt += 1;
                                sum += p;
                                if p < minv { minv = p; }
                                if p > maxv { maxv = p; }
                            }
                        }
                        if cnt > 0 {
                            let mean = sum / (cnt as f64);
                            println!("Causal: {sz} rows; p_causal mean={mean:.6}, min={minv:.6}, max={maxv:.6}");
                        } else {
                            println!("Causal: {sz} rows; p_causal stats unavailable");
                        }
                        printed = true;
                    }
                    Err(_) => eprintln!("No /traces/causal dataset"),
                }
            }
            if rng {
                // Count /traces/rng rows if present
                match hdf5::File::open(&file).and_then(|f| f.dataset("/traces/rng")) {
                    Ok(ds) => {
                        let sz = ds.size();
                        println!("RNG: {sz} rows");
                        printed = true;
                    }
                    Err(_) => eprintln!("No /traces/rng dataset"),
                }
            }
            if compile {
                // Count /compile/* rows if present
                match hdf5::File::open(&file).and_then(|f| f.dataset(DS_RULES)) {
                    Ok(ds) => {
                        let sz = ds.size();
                        println!("Compile/rules: {sz} rows");
                        printed = true;
                    }
                    Err(_) => eprintln!("No /compile/rules dataset"),
                }
                match hdf5::File::open(&file).and_then(|f| f.dataset(DS_SEQUENCE)) {
                    Ok(ds) => {
                        let sz = ds.size();
                        println!("Compile/sequence: {sz} rows");
                        printed = true;
                    }
                    Err(_) => eprintln!("No /compile/sequence dataset"),
                }
            }
            if !printed {
                println!("Nothing to print. Use --model and/or --traces and/or --causal and/or --rng and/or --compile.");
            }
            ExitCode::SUCCESS
        }
    }
}
