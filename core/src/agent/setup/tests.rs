use super::*;
use crate::agent::{handle_mcp, parse_command};
use crate::store::IN_MEMORY;

/// "INITS HR" (IH), empty, as a fresh project in the app.
fn store() -> Arc<ProjectStore> {
    let store = ProjectStore::open(IN_MEMORY.into()).unwrap();
    store.create_project_from(NewProject { key: "IH".into(), ..NewProject::named("INITS HR".into()) }).unwrap();
    store
}

fn run(store: &Arc<ProjectStore>, tool: &str, args: Value) -> Result<Value, CoreError> {
    crate::agent::call(store, tool, &args)
}

/// The call is refused, the message holds `says`, and the store is as it was.
#[track_caller]
fn refused(store: &Arc<ProjectStore>, tool: &str, args: Value, says: &str) {
    let before = store.export_json().unwrap();
    let error = run(store, tool, args).unwrap_err().to_string();
    assert!(error.contains(says), "expected '{says}' in: {error}");
    let without_time = |json: &str| {
        let mut value: Value = serde_json::from_str(json).unwrap();
        value.as_object_mut().unwrap().remove("exported_at");
        value
    };
    assert_eq!(without_time(&before), without_time(&store.export_json().unwrap()), "a refused call changed the store");
}

/// Runs a command line, arguments split by `|`.
fn command(store: &Arc<ProjectStore>, line: &str) -> Result<Value, CoreError> {
    let args: Vec<String> = line.split('|').map(str::to_string).collect();
    match parse_command(&args)? {
        Command::Tool(tool, args) => run(store, tool, args),
        other => panic!("not a tool call: {other:?}"),
    }
}

fn names(list: &Value) -> Vec<&str> {
    list.as_array().unwrap().iter().map(|item| item["name"].as_str().unwrap()).collect()
}

#[test]
fn a_whole_project_is_set_up_over_mcp() {
    let store = store();
    let call = |name: &str, arguments: Value| {
        let message = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": arguments } });
        let answer = handle_mcp(&store, &message).unwrap();
        assert_eq!(answer["result"]["isError"], false, "{answer}");
        serde_json::from_str::<Value>(answer["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
    };
    let modules: Vec<Value> = (1..=12).map(|n| json!({ "name": format!("Module {n}"), "description": "x" })).collect();
    assert_eq!(call("create_modules", json!({ "project": "IH", "items": modules })).as_array().unwrap().len(), 12);
    let labels: Vec<Value> =
        (0..12).map(|n| json!({ "name": format!("Label {n}"), "color": COLORS[n % COLORS.len()] })).collect();
    assert_eq!(call("create_labels", json!({ "project": "IH", "items": labels })).as_array().unwrap().len(), 12);
    let lanes =
        call("create_lane", json!({ "project": "IH", "name": "In Review", "status": "doing", "before": "Done" }));
    assert_eq!(names(&lanes), ["Backlog", "To Do", "In Progress", "In Review", "Done"]);

    // Everything made here works on a task at once, and shows in the project in the order given.
    let task = call(
        "create_task",
        json!({ "project": "IH", "title": "Payroll", "status": "In Review", "labels": ["label 3"], "module": "module 12" }),
    );
    assert_eq!((task["status"].as_str(), task["module"].as_str()), (Some("doing"), Some("Module 12")));
    let project = call("get_project", json!({ "project": "IH" }));
    assert_eq!(names(&project["modules"])[..2], ["Module 1", "Module 2"]);
    assert_eq!(project["labels"][3], json!({ "name": "Label 3", "color": "green" }));
    assert_eq!(project["lanes"][3], json!({ "name": "In Review", "status": "doing", "tasks": 1 }));
}

#[test]
fn bad_modules_are_refused_and_none_are_saved() {
    let store = store();
    run(
        &store,
        "create_modules",
        json!({ "project": "IH", "items": [{ "name": " Payroll ", "description": " Pay " }] }),
    )
    .unwrap();
    let add =
        |items: Value, says: &str| refused(&store, "create_modules", json!({ "project": "IH", "items": items }), says);
    add(json!([{ "name": "Leave" }, { "name": "payroll" }]), "two modules named 'payroll'");
    add(json!([{ "name": "Leave" }, { "name": "LEAVE" }]), "two modules named");
    add(json!([{ "name": "Leave" }, { "name": "  " }]), "Module name cannot be empty");
    add(json!([{ "name": "Leave" }, { "description": "x" }]), "Module name cannot be empty");
    add(json!([{ "name": "Leave", "desc": "x" }]), "Unknown field 'desc'");
    add(json!([{ "name": 5 }]), "'name' must be text");
    add(json!([]), "at least one");
    add(json!("Leave"), "like [{\"name\": \"Launch\"}]");
    let many: Vec<Value> = (0..51).map(|n| json!({ "name": n.to_string() })).collect();
    add(json!(many), "at most 50");
    refused(&store, "create_modules", json!({ "project": "NO", "items": [{ "name": "A" }] }), "IH (INITS HR)");
}

#[test]
fn modules_are_edited_and_deleted_by_name() {
    let store = store();
    let items = json!([{ "name": "Payroll", "description": "Pay" }, { "name": "Leave" }, { "name": "Hiring" }]);
    run(&store, "create_modules", json!({ "project": "IH", "items": items })).unwrap();
    run(&store, "create_task", json!({ "project": "IH", "title": "Payslips", "module": "Payroll" })).unwrap();

    // Two names can swap in one call, and a field left out stays.
    let swapped = json!([{ "module": "payroll", "name": "Leave" }, { "module": "Leave", "name": "Payroll", "description": "Days off" }]);
    let saved = run(&store, "update_modules", json!({ "project": "IH", "items": swapped })).unwrap();
    assert_eq!(
        saved,
        json!([{ "name": "Leave", "description": "Pay" }, { "name": "Payroll", "description": "Days off" }])
    );
    assert_eq!(run(&store, "get_task", json!({ "id": "IH-1" })).unwrap()["module"], "Leave");
    // Its own name in other capitals is not a repeat.
    run(&store, "update_modules", json!({ "project": "IH", "items": [{ "module": "Hiring", "name": "HIRING" }] }))
        .unwrap();

    let edit =
        |items: Value, says: &str| refused(&store, "update_modules", json!({ "project": "IH", "items": items }), says);
    edit(
        json!([{ "module": "Leave", "description": "x" }, { "module": "Nope", "name": "A" }]),
        "This project has: Leave",
    );
    edit(json!([{ "module": "Leave", "name": "hiring" }]), "two modules named 'hiring'");
    edit(json!([{ "module": "Leave", "name": "A" }, { "module": "leave", "name": "B" }]), "listed twice");
    edit(json!([{ "module": "Leave", "name": "" }]), "cannot be empty");
    edit(json!([{ "module": "Leave" }]), "Nothing to change");
    edit(json!([{ "name": "Leave" }]), "'module' is required");

    let delete =
        |names: Value, says: &str| refused(&store, "delete_modules", json!({ "project": "IH", "names": names }), says);
    delete(json!(["Leave", "Nope"]), "No module 'Nope'");
    delete(json!(["Leave", 5]), "list of 1 to 50 names");
    delete(json!([]), "list of 1 to 50 names");
    let gone = run(&store, "delete_modules", json!({ "project": "IH", "names": ["leave", "Hiring"] })).unwrap();
    assert_eq!(gone, json!({ "deleted": ["Leave", "HIRING"] }));
    assert_eq!(run(&store, "get_task", json!({ "id": "IH-1" })).unwrap()["module"], Value::Null, "the task stays");
}

#[test]
fn labels_follow_the_same_rules_and_know_their_colors() {
    let store = store();
    let items = json!([{ "name": "Bug", "color": "Red" }, { "name": "Docs" }]);
    let saved = run(&store, "create_labels", json!({ "project": "IH", "items": items })).unwrap();
    assert_eq!(saved, json!([{ "name": "Bug", "color": "red" }, { "name": "Docs", "color": "blue" }]));
    let add =
        |items: Value, says: &str| refused(&store, "create_labels", json!({ "project": "IH", "items": items }), says);
    add(
        json!([{ "name": "New" }, { "name": "Odd", "color": "magenta" }]),
        "'magenta' is not a color here. Use one of: indigo, blue",
    );
    add(json!([{ "name": "New" }, { "name": "bug" }]), "two labels named 'bug'");
    add(json!([{ "name": "" }]), "Label name cannot be empty");
    add(json!([{ "name": "New", "colour": "red" }]), "The fields are: name, color");

    run(&store, "create_task", json!({ "project": "IH", "title": "Crash", "labels": ["Bug"] })).unwrap();
    let items = json!([{ "label": "bug", "name": "Defect" }, { "label": "Docs", "color": "teal" }]);
    let saved = run(&store, "update_labels", json!({ "project": "IH", "items": items })).unwrap();
    assert_eq!(saved, json!([{ "name": "Defect", "color": "red" }, { "name": "Docs", "color": "teal" }]));
    assert_eq!(run(&store, "get_task", json!({ "id": "IH-1" })).unwrap()["labels"], json!(["Defect"]));
    let edit =
        |items: Value, says: &str| refused(&store, "update_labels", json!({ "project": "IH", "items": items }), says);
    edit(json!([{ "label": "Defect", "color": "plaid" }]), "not a color");
    edit(json!([{ "label": "Defect", "name": "Docs" }]), "two labels named 'Docs'");
    edit(json!([{ "label": "Bug", "color": "red" }]), "This project has: Defect, Docs");

    refused(&store, "delete_labels", json!({ "project": "IH", "names": ["Docs", "Bug"] }), "No label 'Bug'");
    run(&store, "delete_labels", json!({ "project": "IH", "names": ["Defect"] })).unwrap();
    assert_eq!(run(&store, "get_task", json!({ "id": "IH-1" })).unwrap()["labels"], json!([]));
}

#[test]
fn a_name_the_app_used_twice_is_not_guessed_at() {
    let store = store();
    let project = store.projects(false).unwrap().remove(0);
    for color in ["red", "blue"] {
        store.create_label(project.id.clone(), "Bug".into(), color.into()).unwrap();
    }
    refused(
        &store,
        "delete_labels",
        json!({ "project": "IH", "names": ["Bug"] }),
        "More than one label is named 'Bug'",
    );
    // The repeat doesn't get in the way of other work.
    run(&store, "create_labels", json!({ "project": "IH", "items": [{ "name": "Docs" }] })).unwrap();
}

#[test]
fn lanes_go_where_they_are_put() {
    let store = store();
    let add = |args: Value| {
        let mut all = json!({ "project": "IH" });
        all.as_object_mut().unwrap().extend(args.as_object().unwrap().clone());
        run(&store, "create_lane", all).unwrap()
    };
    assert_eq!(
        names(&add(json!({ "name": "Review", "status": "doing" }))),
        ["Backlog", "To Do", "In Progress", "Review", "Done"]
    );
    add(json!({ "name": "Ready", "status": "todo", "after": "backlog" }));
    let lanes = add(json!({ "name": "Shipped", "status": "done" }));
    assert_eq!(names(&lanes), ["Backlog", "Ready", "To Do", "In Progress", "Review", "Done", "Shipped"]);

    let lanes = run(
        &store,
        "update_lane",
        json!({ "project": "IH", "lane": "review", "name": "In Review", "before": "To Do" }),
    )
    .unwrap();
    assert_eq!(names(&lanes)[..4], ["Backlog", "Ready", "In Review", "To Do"]);
    let lanes = run(&store, "update_lane", json!({ "project": "IH", "lane": "Ready", "after": "Shipped" })).unwrap();
    assert_eq!(names(&lanes)[6], "Ready");
    run(&store, "update_lane", json!({ "project": "IH", "lane": "Backlog", "name": "Ideas" })).unwrap();

    let no = |args: Value, says: &str| refused(&store, "create_lane", args, says);
    no(json!({ "project": "IH", "name": "QA" }), "'status' is required");
    no(json!({ "project": "IH", "name": " ", "status": "doing" }), "'name' is required");
    no(json!({ "project": "IH", "name": "QA", "status": "later" }), "Use todo, doing or done");
    no(json!({ "project": "IH", "name": "QA", "status": "backlog" }), "single backlog");
    no(json!({ "project": "IH", "name": "in review", "status": "doing" }), "two lanes named");
    no(json!({ "project": "IH", "name": "Completed", "status": "doing" }), "must have the status done, not doing");
    no(json!({ "project": "IH", "name": "QA", "status": "doing", "before": "Nope" }), "No lane 'Nope'");
    no(
        json!({ "project": "IH", "name": "QA", "status": "doing", "before": "Ideas" }),
        "Nothing goes before the backlog",
    );
    no(json!({ "project": "IH", "name": "QA", "status": "doing", "before": "Done", "after": "Done" }), "not both");

    let no = |args: Value, says: &str| refused(&store, "update_lane", args, says);
    no(json!({ "project": "IH", "lane": "Done" }), "Nothing to change");
    no(json!({ "project": "IH", "lane": "Done", "name": "Finished", "before": "Nope" }), "No lane 'Nope'");
    no(json!({ "project": "IH", "lane": "Done", "after": "Done" }), "next to itself");
    no(json!({ "project": "IH", "lane": "Done", "name": "Shipped" }), "two lanes named");
    no(json!({ "project": "IH", "lane": "To Do", "status": "done" }), "must have the status todo");
    no(json!({ "project": "IH", "lane": "Ideas", "after": "Done" }), "can't be moved");
    no(json!({ "project": "IH", "lane": "Ideas", "status": "doing" }), "stays the backlog");
}

#[test]
fn a_lanes_tasks_follow_its_status_and_move_when_it_goes() {
    let store = store();
    run(&store, "create_lane", json!({ "project": "IH", "name": "QA", "status": "doing" })).unwrap();
    for title in ["One", "Two"] {
        run(&store, "create_task", json!({ "project": "IH", "title": title, "status": "QA" })).unwrap();
    }
    run(&store, "archive_task", json!({ "id": "IH-2" })).unwrap();
    run(&store, "update_lane", json!({ "project": "IH", "lane": "QA", "status": "done" })).unwrap();
    let task = run(&store, "get_task", json!({ "id": "IH-1" })).unwrap();
    assert_eq!(task["status"], "done");
    assert!(task["completed_at"].is_number());

    let delete = |args: Value, says: &str| refused(&store, "delete_lane", args, says);
    delete(json!({ "project": "IH", "lane": "QA" }), "holds 2 task(s)");
    delete(json!({ "project": "IH", "lane": "QA", "move_tasks_to": "QA" }), "another lane");
    delete(json!({ "project": "IH", "lane": "QA", "move_tasks_to": "Nope" }), "No lane 'Nope'");
    delete(json!({ "project": "IH", "lane": "Backlog" }), "backlog can't be deleted");
    let gone = run(&store, "delete_lane", json!({ "project": "IH", "lane": "QA", "move_tasks_to": "To Do" })).unwrap();
    assert_eq!(gone, json!({ "deleted": "QA", "tasks_moved": 2, "moved_to": "To Do" }));
    let task = run(&store, "get_task", json!({ "id": "IH-1" })).unwrap();
    assert_eq!((task["status"].as_str(), task["completed_at"].clone()), (Some("todo"), Value::Null));
    // An empty lane needs no other.
    let gone = run(&store, "delete_lane", json!({ "project": "IH", "lane": "Done" })).unwrap();
    assert_eq!(gone, json!({ "deleted": "Done", "tasks_moved": 0 }));
}

#[test]
fn projects_are_made_changed_and_deleted() {
    let store = store();
    let args = json!({ "name": "Website", "key": "web", "color": "Teal", "icon": "🌍", "notes": "Relaunch" });
    let made = run(&store, "create_project", args).unwrap();
    assert_eq!(
        (made["key"].as_str(), made["color"].as_str(), made["icon"].as_str()),
        (Some("WEB"), Some("teal"), Some("🌍"))
    );
    assert_eq!((made["notes"].as_str(), names(&made["lanes"]).len()), (Some("Relaunch"), 4));
    assert_eq!(run(&store, "create_project", json!({ "name": "Side Work" })).unwrap()["key"], "SW");

    let no = |args: Value, says: &str| refused(&store, "create_project", args, says);
    no(json!({}), "'name' is required");
    no(json!({ "name": "website" }), "already exists (WEB)");
    no(json!({ "name": "Other", "key": "IH" }), "already uses the key IH");
    no(json!({ "name": "Other", "key": "TOOLONG" }), "1 to 5 letters");
    no(json!({ "name": "Other", "color": "beige" }), "not a color");
    no(json!({ "name": "Other", "theme": "x" }), "Unknown field 'theme'");

    run(&store, "create_task", json!({ "project": "WEB", "title": "Header" })).unwrap();
    let changed = run(&store, "update_project", json!({ "project": "WEB", "key": "SITE", "color": "pink" })).unwrap();
    assert_eq!((changed["key"].as_str(), changed["notes"].as_str()), (Some("SITE"), Some("Relaunch")));
    assert_eq!(run(&store, "get_task", json!({ "id": "SITE-1" })).unwrap()["title"], "Header");
    let no = |args: Value, says: &str| refused(&store, "update_project", args, says);
    no(json!({ "project": "SITE" }), "Nothing to change");
    no(json!({ "project": "SITE", "name": "INITS hr" }), "already exists (IH)");
    no(json!({ "project": "SITE", "name": "New", "key": "IH" }), "already uses the key");
    no(json!({ "project": "SITE", "name": "New", "archived": "perhaps" }), "must be true or false");

    // Archived projects leave the list and can be listed on their own, then brought back.
    run(&store, "update_project", json!({ "project": "SITE", "archived": true })).unwrap();
    assert_eq!(names(&run(&store, "list_projects", json!({})).unwrap()), ["INITS HR", "Side Work"]);
    assert_eq!(names(&run(&store, "list_projects", json!({ "archived": true })).unwrap()), ["Website"]);
    run(&store, "update_project", json!({ "project": "SITE", "archived": false })).unwrap();

    refused(&store, "delete_project", json!({ "project": "Website" }), "needs the project's key: SITE");
    let gone = run(&store, "delete_project", json!({ "project": "site" })).unwrap();
    assert_eq!(gone, json!({ "deleted": "SITE", "name": "Website", "tasks_deleted": 1 }));
    assert!(run(&store, "get_project", json!({ "project": "SITE" })).is_err());
    assert_eq!(names(&run(&store, "list_projects", json!({})).unwrap()), ["INITS HR", "Side Work"]);
}

#[test]
fn the_commands_do_what_the_tools_do() {
    let store = store();
    assert_eq!(command(&store, "project|add|Side|Work|--key|SW|--color|red").unwrap()["name"], "Side Work");
    assert_eq!(command(&store, "project|edit|SW|--notes|Later").unwrap()["notes"], "Later");
    assert_eq!(command(&store, "project|archive|SW").unwrap()["archived"], true);
    assert_eq!(names(&command(&store, "projects|--archived").unwrap()), ["Side Work"]);
    assert_eq!(command(&store, "project|restore|SW").unwrap()["archived"], false);
    assert_eq!(command(&store, "project|delete|SW|--yes").unwrap()["deleted"], "SW");

    command(&store, "module|add|IH|Core HR|--description|People records").unwrap();
    command(&store, r#"module|add|IH|--items|[{"name": "Payroll"}, {"name": "Leave"}]"#).unwrap();
    command(&store, "module|edit|IH|Leave|--name|Time off").unwrap();
    command(&store, "module|delete|IH|Payroll|--yes").unwrap();
    command(&store, "label|add|IH|Bug|--color|red").unwrap();
    command(&store, "label|edit|IH|Bug|--color|orange").unwrap();
    command(&store, "lane|add|IH|In|Review|--status|doing|--before|Done").unwrap();
    command(&store, "lane|edit|IH|In Review|--after|To Do").unwrap();
    let project = command(&store, "project|IH").unwrap();
    assert_eq!(
        project["modules"],
        json!([{ "name": "Core HR", "description": "People records" }, { "name": "Time off", "description": "" }])
    );
    assert_eq!(project["labels"], json!([{ "name": "Bug", "color": "orange" }]));
    assert_eq!(names(&project["lanes"]), ["Backlog", "To Do", "In Review", "In Progress", "Done"]);
    command(&store, "add|IH|Check|--status|In Review").unwrap();
    let gone = command(&store, "lane|delete|IH|In Review|--move-tasks-to|Done|--yes").unwrap();
    assert_eq!(gone["moved_to"], "Done");
    command(&store, "label|delete|IH|Bug|--yes").unwrap();
}

#[test]
fn commands_refuse_typos_and_deletes_without_yes() {
    let parse = |line: &str| parse_command(&line.split('|').map(str::to_string).collect::<Vec<_>>());
    for line in ["project|delete|IH", "module|delete|IH|Payroll", "label|delete|IH|Bug", "lane|delete|IH|QA"] {
        match parse(line).unwrap() {
            Command::Refused(message) => assert!(message.contains("--yes"), "{message}"),
            other => panic!("{line} ran: {other:?}"),
        }
    }
    for line in [
        "project",
        "module",
        "module|IH",
        "module|add|IH",
        "label|edit|IH",
        "lane|add|IH",
        "lane|IH",
        "module|delete|IH|--yes",
    ] {
        assert!(parse(line).unwrap_err().to_string().starts_with("Usage: openboard"), "{line}");
    }
    for (line, option) in [
        ("module|add|IH|Payroll|--desc|x", "--desc"),
        ("label|add|IH|Bug|--description|x", "--description"),
        ("lane|edit|IH|QA|--move-tasks-to|Done", "--move-tasks-to"),
        ("project|IH|--color|red", "--color"),
        ("project|archive|IH|--name|x", "--name"),
    ] {
        let error = parse(line).unwrap_err().to_string();
        assert!(error.contains(&format!("Unknown option {option} ")), "{line}: {error}");
    }
}
