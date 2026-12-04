// Marker for mcp-lint: #[cfg(test)]
//! `:w NAME` and friends parse to a write to another file; plain `:w`
//! stays a save of the buffer's own file.

use super::ex::{parse_ex_full, ExCommand};

fn parse(cmd: &str) -> Option<ExCommand> {
    parse_ex_full(cmd, 0, 100, None)
}

fn write_to(path: &str, force: bool, quit: bool) -> Option<ExCommand> {
    Some(ExCommand::WriteTo {
        path: path.to_string(),
        force,
        quit,
    })
}

#[test]
fn a_name_after_w_writes_there() {
    assert_eq!(parse("w notes/copy.md"), write_to("notes/copy.md", false, false));
    assert_eq!(parse("write   backup.txt  "), write_to("backup.txt", false, false));
}

#[test]
fn a_bang_replaces_an_existing_file() {
    assert_eq!(parse("w! backup.txt"), write_to("backup.txt", true, false));
    assert_eq!(parse("w!backup.txt"), write_to("backup.txt", true, false));
}

#[test]
fn wq_and_x_with_a_name_write_and_close() {
    assert_eq!(parse("wq out.md"), write_to("out.md", false, true));
    assert_eq!(parse("x out.md"), write_to("out.md", false, true));
}

#[test]
fn without_a_name_it_is_a_save_of_the_buffer() {
    assert_eq!(parse("w"), Some(ExCommand::Save));
    assert_eq!(parse("w!"), Some(ExCommand::Save));
    assert_eq!(parse("wq"), Some(ExCommand::SaveQuit));
}
