use tauri::AppHandle;

use super::cloud::{Connection, Snapshot};
use super::layout::{safe_name, Layout, SHARED_FOLDER, TEAMS_FOLDER};
use super::records;
use super::space::{Features, MirrorReport, SpaceSync};
use crate::db::Store;
use crate::join_path;
use crate::accounts::spaces::in_space;
use crate::cloud::sync;

const PERSONAL_SPACE: &str = "personal";
const SHARED_SPACE: &str = "shared";
const VIEWER_ROLE: &str = "viewer";

struct SpacePlan {
    key: String,
    team_id: Option<String>,
    base: String,
    writable: bool,
    shared: bool,
}

fn plans(connection: &Connection, root: &str, report: &mut MirrorReport) -> Vec<SpacePlan> {
    let mut plans = vec![SpacePlan { key: PERSONAL_SPACE.to_string(), team_id: None, base: root.to_string(), writable: true, shared: false }];
    match in_space(None, || sync::list_spaces(connection.server_url, connection.token)) {
        Ok(teams) => plans.extend(teams.into_iter().map(|team| SpacePlan {
            base: join_path(&join_path(root, TEAMS_FOLDER), &safe_name(&team.name)),
            writable: team.role != VIEWER_ROLE,
            key: team.id.clone(),
            team_id: Some(team.id),
            shared: false,
        })),
        Err(error) => report.problems.push(format!("Teams: {error}")),
    }
    plans.push(SpacePlan { key: SHARED_SPACE.to_string(), team_id: None, base: join_path(root, SHARED_FOLDER), writable: false, shared: true });
    plans
}

fn snapshot(connection: &Connection, plan: &SpacePlan) -> Result<Snapshot, String> {
    if plan.shared { connection.shared_snapshot() } else { connection.owned_snapshot() }
}

pub fn run(app: &AppHandle, store: &Store, server_url: &str, token: &str, root: &str) -> MirrorReport {
    let mut report = MirrorReport::default();
    let root = root.trim_matches('/').to_string();
    let features = sync::check_compatibility(server_url).features;
    let features = Features {
        renames: features.iter().any(|feature| feature == "renames"),
        drawings: features.iter().any(|feature| feature == "drawing-scenes"),
    };
    let connection = Connection { server_url, token };
    let root_layout = Layout { app, store, base: root.clone() };
    if !root_layout.exists(&root) {
        if let Err(error) = records::forget_all(store) {
            report.problems.push(format!("{root}: {error}"));
            return report;
        }
    }

    for plan in plans(&connection, &root, &mut report) {
        let layout = Layout { app, store, base: plan.base.clone() };
        if let Err(error) = layout.full(&plan.base).and_then(|full| std::fs::create_dir_all(full).map_err(|e| e.to_string())) {
            report.problems.push(format!("{}: {error}", plan.base));
            continue;
        }
        let space_report = in_space(plan.team_id.clone(), || match snapshot(&connection, &plan) {
            Ok(snapshot) => SpaceSync {
                layout,
                cloud: &connection,
                key: plan.key.clone(),
                root: root.clone(),
                writable: plan.writable,
                shared: plan.shared,
                features,
                snapshot,
                records: Vec::new(),
                report: MirrorReport::default(),
            }
            .run(),
            Err(error) => MirrorReport { problems: vec![format!("{}: {error}", plan.base)], ..MirrorReport::default() },
        });
        report.add(space_report);
    }
    report
}
