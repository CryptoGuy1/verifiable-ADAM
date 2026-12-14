//! Independent post-close check of the preserved publication archive. Does not
//! edit original reports or claim live currentness/protected checkpoint custody.
use serde::Deserialize;
use serde_json::json;
use std::{fs, fs::OpenOptions, path::Path};
use veri_adam_records::{Disclosure, Record, Request, Signed, Trust, audit, checker};
#[derive(Deserialize)]
struct Input {
    r: Record,
    d: Disclosure,
    q: Request,
}
fn run() -> Result<bool, Box<dyn std::error::Error>> {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() != 3 {
        return Err("usage: verify_publication ARCHIVE NEW_REPORT.json".into());
    }
    let source = Path::new(&args[1]);
    let t: Trust = serde_json::from_slice(&fs::read(source.join("trust.json"))?)?;
    let c: Input = serde_json::from_slice(&fs::read(source.join("publication-input.json"))?)?;
    let original: serde_json::Value =
        serde_json::from_slice(&fs::read(source.join("publication.json"))?)?;
    let mut rows = vec![];
    for name in [
        "valid-and-duplicate",
        "ack-at-expiry",
        "sign-at-expiry",
        "clock-rollback",
        "historical",
        "replacement-before-publication",
    ] {
        let dir = source.join(format!("journal-{name}"));
        let row = original["scenarios"]
            .as_array()
            .ok_or("missing scenarios")?
            .iter()
            .find(|r| r["name"] == name)
            .ok_or("missing scenario")?;
        let pin: Signed<audit::Checkpoint> = serde_json::from_value(row["checkpoint"].clone())?;
        let journal = audit::verify(&dir, &t, Some(&pin));
        let mut passed = journal.is_ok();
        let mut receipt_verification = None;
        if name == "valid-and-duplicate" {
            let receipt = serde_json::from_slice(&fs::read(dir.join("receipt.json"))?)?;
            let check = audit::verify_release(&receipt, &c.r, &t, &dir, Some(&pin));
            passed &= check.is_ok()
                && checker::check(&c.r, Some(&c.d), &t, &c.q).outcome
                    == "verified_current_awaiting_recording";
            receipt_verification = Some(check);
        } else {
            passed &= !dir.join("receipt.json").exists() && row["authorized"] == false;
        }
        rows.push(
            json!({"name":name,"passed":passed,"journal":journal,"receipt":receipt_verification,
            "original_harness_passed":row["passed"],"original_refusal":row["reason"]}),
        );
    }
    let passed = rows.iter().all(|r| r["passed"] == true);
    let file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&args[2])?;
    serde_json::to_writer_pretty(
        file,
        &json!({"all_passed":passed,"rows":rows,
        "correction":"Original valid-receipt verification was attempted while the writer held an exclusive file lock. Post-close verification is the supported path; no production lock or authorization policy changed.",
        "limits":"Refusals are original observed outcomes with verified journals and absent receipts; fresh clock-path regression is separate. No live currentness or independent protected pin custody is established."}),
    )?;
    println!("post-close publication review: all_passed={passed}");
    Ok(passed)
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(true) => std::process::ExitCode::SUCCESS,
        Ok(false) => std::process::ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}
