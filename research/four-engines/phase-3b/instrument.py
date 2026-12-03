"""Install campaign-only timing and publisher observations in a scratch archive."""
import pathlib
import shutil
import sys

root = pathlib.Path(sys.argv[1]) / "crates/ferreth-compiler"
sources = pathlib.Path(__file__).resolve().parent
orchestrator = root / "src/orchestrator.rs"
code = orchestrator.read_text()
changes = {
    "    let mut executor = RvemuExecutor::new()?;": """    let constructor_start = std::time::Instant::now();
    let mut executor = RvemuExecutor::new()?;
    let construction = constructor_start.elapsed();""",
    "    let body_report = executor.execute_until": """    let guest_start = std::time::Instant::now();
    let body_report = executor.execute_until""",
    "    let guest_result = read_guest_result": """    let execution = guest_start.elapsed();
    let guest_result = read_guest_result""",
    "    Ok(OrchestratorResult {": """    crate::phase3b_observer::record(body_report.exit_pc, construction, execution);
    Ok(OrchestratorResult {""",
}
for before, after in changes.items():
    assert code.count(before) == 1, before
    code = code.replace(before, after)
orchestrator.write_text(code)
with (root / "src/lib.rs").open("a") as lib:
    lib.write("\n#[doc(hidden)]\npub mod phase3b_observer;\n")
shutil.copyfile(sources / "phase3b_observer.rs", root / "src/phase3b_observer.rs")
(root / "examples").mkdir(exist_ok=True)
shutil.copyfile(sources / "endurance.rs", root / "examples/phase3b_endurance.rs")
