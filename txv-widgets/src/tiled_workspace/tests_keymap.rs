// Marker for mcp-lint: #[cfg(test)]
//! The workspace keymap can be turned off, and every command has its own id.

use std::collections::HashSet;

use txv_core::prelude::*;

use super::commands::*;
use super::keymap::WorkspaceKeymap;
use super::TiledWorkspace;

fn workspace() -> TiledWorkspace {
    super::tests::three_panel_workspace()
}

#[test]
fn an_unbound_keymap_leaves_every_key_to_the_application() {
    let mut ws = workspace();
    ws.set_keymap(WorkspaceKeymap::unbound());
    let toggle_tree = Event::Key(KeyEvent::new(KeyCode::Char(','), KeyMod::ALT));
    assert_eq!(ws.handle(&toggle_tree), HandleResult::Ignored);
    let zoom = Event::Key(KeyEvent::new(KeyCode::Char('/'), KeyMod::ALT));
    assert_eq!(ws.handle(&zoom), HandleResult::Ignored);
}

#[test]
fn workspace_commands_have_distinct_ids() {
    let ids = [
        CM_TW_TOGGLE_TREE,
        CM_TW_TOGGLE_TOOLS,
        CM_TW_SHOW_PANEL,
        CM_TW_HIDE_PANEL,
        CM_TW_FOCUS_PANEL,
        CM_TW_ZOOM,
        CM_TW_FOCUS_LEFT,
        CM_TW_FOCUS_RIGHT,
        CM_TW_FOCUS_UP,
        CM_TW_FOCUS_DOWN,
        CM_TW_GROW_H,
        CM_TW_SHRINK_H,
        CM_TW_GROW_V,
        CM_TW_SHRINK_V,
        CM_TW_TAB_DROPDOWN,
        CM_TW_TAB_DROPDOWN_UP,
        CM_TW_TAB_DROPDOWN_DOWN,
        CM_TW_TAB_DROPDOWN_CLOSE,
        CM_TW_ACTIVATE_TAB,
        CM_TW_LAYOUT_CYCLE,
        CM_TW_CYCLE_SUBPANEL,
        CM_TW_MOVE_TAB_SUBPANEL,
        CM_TW_GROW_SUBPANEL,
        CM_TW_SHRINK_SUBPANEL,
        CM_TW_SPLIT_H,
        CM_TW_SPLIT_V,
        CM_TW_CLOSE_SUBPANEL,
        CM_TW_CLOSE_OTHER_SUBPANEL,
        CM_TW_EQUALIZE_SUBPANEL,
        CM_TW_MOVE_TAB_LEFT,
        CM_TW_MOVE_TAB_RIGHT,
        CM_TW_TAB_NEXT,
        CM_TW_TAB_PREV,
        CM_TW_TAB_CLOSE,
        CM_TW_LAYOUT_SET,
    ];
    let unique: HashSet<CommandId> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len(), "two CM_TW_* commands share an id");
    assert!(ids.iter().all(|id| *id < CM_TW_MAX), "an id is past CM_TW_MAX");
}
