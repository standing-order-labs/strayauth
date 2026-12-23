//! The output shown in the documentation is what the example prints.

#[path = "../examples/vaults.rs"]
mod vaults;

fn shows(page: &str, name: &str) {
    let output = vaults::output();
    // Git may check files out with Windows line endings.
    let page = page.replace("\r\n", "\n");
    assert!(
        page.contains(&format!("```text\n{output}```")),
        "{name} should show:\n{output}"
    );
}

#[test]
fn the_readme_shows_the_real_output() {
    shows(include_str!("../../../README.md"), "README.md");
}

#[test]
fn getting_started_shows_the_real_output() {
    shows(
        include_str!("../../../docs/getting-started.md"),
        "docs/getting-started.md",
    );
}
