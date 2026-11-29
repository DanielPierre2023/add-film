mod cli;
mod workflows;

fn add_film_command() -> std::process::Command {
    let executable = std::env::var_os("NEXTEST_BIN_EXE_add_film_cli").unwrap_or_else(|| env!("CARGO_BIN_EXE_add-film-cli").into());
    std::process::Command::new(executable)
}

#[test]
fn cli_executable_is_resolved() {
    assert!(std::path::Path::new(add_film_command().get_program()).is_file());
}
