//! `:w NAME`, `:w! NAME`, `:wq NAME` and `:x NAME`: write the buffer to
//! another file, vim-style. The buffer keeps its own file name.

use super::ex::ExCommand;
use super::ex_commands::ExCmdId;

/// The write command for `rest` (what follows `w`, `wq` or `x`): `!` first
/// means replace an existing file; a name means write there. None when
/// there is no name, which is a plain save of the buffer's own file.
pub(super) fn parse_write_to(cmd_id: ExCmdId, rest: &str) -> Option<ExCommand> {
    let (force, name) = match rest.strip_prefix('!') {
        Some(after) => (true, after.trim()),
        None => (false, rest.trim()),
    };
    if name.is_empty() {
        return None;
    }
    Some(ExCommand::WriteTo {
        path: name.to_string(),
        force,
        quit: cmd_id != ExCmdId::Write,
    })
}
