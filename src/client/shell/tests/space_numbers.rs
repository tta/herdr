use super::*;
use crate::protocol::ClientShellWorktree;

fn space(id: &str, label: &str, number: usize) -> ClientShellWorkspace {
    ClientShellWorkspace {
        workspace_id: id.into(),
        active_tab_id: format!("tab_{id}"),
        new_workspace_cwd: "/repo".into(),
        number,
        label: label.into(),
        custom_label: false,
        branch: None,
        git_ahead_behind: None,
        tokens: Vec::new(),
        worktree: None,
        focused: false,
        agent_status: AgentStatus::Idle,
    }
}

fn grouped_spaces() -> Vec<ClientShellWorkspace> {
    let mut parent = space("ws_1", "herdr", 1);
    parent.worktree = Some(ClientShellWorktree {
        key: "repo".into(),
        label: "repo".into(),
        is_linked_worktree: false,
    });
    parent.focused = true;
    let mut child = space("ws_2", "herdr", 2);
    child.branch = Some("worktree/feature".into());
    child.worktree = Some(ClientShellWorktree {
        key: "repo".into(),
        label: "repo".into(),
        is_linked_worktree: true,
    });
    vec![parent, child, space("ws_3", "other", 3)]
}

fn numbered_state(config: &Config, workspaces: Vec<ClientShellWorkspace>) -> ClientShellState {
    let mut projected = snapshot();
    projected.workspaces = workspaces;
    projected.workspaces[0].focused = true;
    projected.focused_workspace_id = Some(projected.workspaces[0].workspace_id.clone());
    let mut state = ClientShellState::new(ClientShellConfig::from_config(config));
    state.set_snapshot(Box::new(projected));
    state.set_pane_surface(surface());
    state
}

fn first_row(frame: &FrameData, rect: Rect) -> String {
    frame_rows(frame)[rect.y as usize]
        .chars()
        .skip(rect.x as usize)
        .take(rect.width as usize)
        .collect::<String>()
        .trim_end()
        .to_string()
}

fn rendered_space_rows(frame: &FrameData, state: &ClientShellState) -> Vec<(String, String)> {
    state
        .hits
        .workspaces
        .iter()
        .map(|hit| (hit.workspace_id.clone(), first_row(frame, hit.rect)))
        .collect()
}

#[test]
fn expanded_sidebar_numbers_spaces_from_one_in_list_order() {
    let mut state = numbered_state(
        &Config::default(),
        vec![
            space("ws_1", "first", 1),
            space("ws_2", "second", 2),
            space("ws_3", "third", 3),
        ],
    );
    let frame = state.compose(80, 24).expect("numbered spaces frame");

    assert_eq!(
        rendered_space_rows(&frame, &state),
        vec![
            ("ws_1".into(), "1  ○ first".into()),
            ("ws_2".into(), "2  ○ second".into()),
            ("ws_3".into(), "3  ○ third".into()),
        ]
    );
}

#[test]
fn nested_worktree_spaces_keep_their_list_numbers() {
    let mut state = numbered_state(&Config::default(), grouped_spaces());
    let frame = state.compose(80, 24).expect("grouped spaces frame");

    let rows = rendered_space_rows(&frame, &state);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].0, "ws_1");
    assert!(rows[0].1.starts_with("1  ○ herdr"), "{rows:?}");
    assert!(rows[0].1.ends_with("▾"), "{rows:?}");
    assert_eq!(
        rows[1..],
        vec![
            ("ws_2".into(), "2    └─ ○ feature".into()),
            ("ws_3".into(), "3  ○ other".into()),
        ]
    );
}

#[test]
fn space_numbers_match_indexed_switch_workspace_targets() {
    let mut state = numbered_state(&Config::default(), grouped_spaces());
    let frame = state.compose(80, 24).expect("grouped spaces frame");
    let snapshot = state.snapshot.as_deref().expect("snapshot");
    let entries = state.navigation_workspace_entries(snapshot);

    assert_eq!(entries.len(), state.hits.workspaces.len());
    for (index, entry) in entries.iter().enumerate() {
        let target = &snapshot.workspaces[entry.index];
        let hit = &state.hits.workspaces[index];
        assert_eq!(hit.workspace_id, target.workspace_id);
        let row = first_row(&frame, hit.rect);
        assert!(
            row.starts_with(&format!("{:<2}", index + 1)),
            "switch_workspace {index} targets {} but renders {row:?}",
            target.workspace_id
        );
    }
}

#[test]
fn space_numbers_can_be_disabled_in_ui_config() {
    let mut config = Config::default();
    config.ui.show_space_numbers = false;
    let mut state = numbered_state(
        &config,
        vec![space("ws_1", "first", 1), space("ws_2", "second", 2)],
    );
    let frame = state.compose(80, 24).expect("unnumbered spaces frame");

    assert_eq!(
        rendered_space_rows(&frame, &state),
        vec![
            ("ws_1".into(), " ○ first".into()),
            ("ws_2".into(), " ○ second".into()),
        ]
    );
}
