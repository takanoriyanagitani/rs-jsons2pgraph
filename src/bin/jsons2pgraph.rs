use std::io;
use std::process::ExitCode;

use rs_jsons2pgraph::Cfg;

fn io_cfg() -> impl FnOnce() -> Result<Cfg, io::Error> {
    move || Ok(Cfg::default())
}

fn io_main() -> impl FnOnce() -> Result<(), io::Error> {
    || {
        let cfg = io_cfg()()?;
        cfg.stdin2json2graph2dot2stdout()
    }
}

fn sub() -> Result<(), io::Error> {
    io_main()()
}

fn main() -> ExitCode {
    sub().map(|_| ExitCode::SUCCESS).unwrap_or_else(|e| {
        eprintln!("{e}");
        ExitCode::FAILURE
    })
}
