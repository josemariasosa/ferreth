// Standalone research executable. Built with run.py outside Cargo targets.
mod constants;
mod layout;
mod reference;
#[path = "../../crates/ferreth-conformance/tests/support/revm_frame.rs"]
mod revm_frame;

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("constants") => constants::run(),
        Some("revm") => reference::run(),
        Some("literal") => constants::literal(),
        Some("layout") => layout::run(),
        _ => panic!("expected constants, literal, revm or layout"),
    }
}
