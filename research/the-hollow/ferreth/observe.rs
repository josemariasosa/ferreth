// Included in orchestrator.rs only in a disposable qualification checkout.
fn record_qualification_frame(
    image: &[u8],
    initial_stack: &[U256],
    body: &crate::rv64::executor::ExecutionReport,
    termination: &crate::rv64::executor::ExecutionReport,
    guest: &GuestResult,
    total: u64,
) {
    use std::{
        fs::{self, OpenOptions},
        hash::{DefaultHasher, Hash, Hasher},
        io::{ErrorKind, Write},
        path::PathBuf,
    };

    let Some(output) = std::env::var_os("FERRETH_HOLLOW_OUTPUT").map(PathBuf::from) else {
        return;
    };
    let mut hasher = DefaultHasher::new();
    image.hash(&mut hasher);
    let key = format!("{:016x}", hasher.finish());
    let path = output.join("images").join(&key);
    // Runs are serial. The hash is a lookup key and every match is checked
    // against the complete bytes, locally and across configurations.
    match fs::read(&path) {
        Ok(previous) => assert!(previous == image, "image key collision: {key}"),
        Err(error) if error.kind() == ErrorKind::NotFound => fs::write(path, image).unwrap(),
        Err(error) => panic!("read image {key}: {error}"),
    }
    writeln!(
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(output.join("frames.txt"))
            .unwrap(),
        "{:?}\t{key}\t{initial_stack:?}\t{body:?}\t{termination:?}\t{guest:?}\t{total}",
        std::thread::current().name(),
    )
    .unwrap();
}
