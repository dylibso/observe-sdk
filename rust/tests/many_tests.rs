#[cfg(test)]
mod tests {
    use anyhow::Result;
    use std::process::Command;

    mod helpers;

    #[test]
    fn integration_many() -> Result<()> {
        // cargo run --example many ../test/test.c.instr.wasm
        let output = Command::new("cargo")
            .args(&["run", "--example", "many", "../test/test.c.instr.wasm"])
            .output()
            .expect("Failed to run the example `examples/basic`");

        let output = String::from_utf8(output.stdout)?;
        // The instances share stdout and run concurrently, and a guest may
        // emit one line as more than one write, so lines from different
        // instances can interleave. Count greetings rather than whole lines.
        let hellos = output.matches("Hello, world").count();

        // First test that the modules ran the expected number of times
        assert_eq!(hellos, 250);

        Ok(())
    }
}
