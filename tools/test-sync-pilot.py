#!/usr/bin/env python3
"""Exercise prototype routes with curl and synthetic devices in an isolated store.

The provider callback does not run in this test. The fixture simulates completed
Google verification by marking only its temporary attempts approved.
"""

import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import secrets
import socket
import sqlite3
import subprocess
import tempfile
import time
from urllib.parse import parse_qs, urlparse
from uuid import uuid4


ROOT = Path(__file__).resolve().parents[1]
BINARY = ROOT / "core/target/debug/openboard-sync"
OWNER_FIXTURE = "100000000000000000001"


def encode(value):
    return base64.urlsafe_b64encode(value).rstrip(b"=").decode()


def local_origin():
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        return f"http://127.0.0.1:{listener.getsockname()[1]}"


def run(directory, evidence):
    origin = local_origin()
    client = directory / "google.json"
    client.write_text(json.dumps({"web": {
        "client_id": "fixture.apps.googleusercontent.com",
        "client_secret": "fixture",
        "redirect_uris": [origin + "/v1/auth/google/callback"],
    }}))
    client.chmod(0o600)
    database = directory / "auth.sqlite"
    env = {
        **os.environ,
        "OPENBOARD_SYNC_BIND": origin.split("//")[1],
        "OPENBOARD_SYNC_ORIGIN": origin,
        "OPENBOARD_GOOGLE_OWNER_SUB": OWNER_FIXTURE,
        "OPENBOARD_GOOGLE_CLIENT_FILE": str(client),
        "OPENBOARD_SYNC_DB": str(database),
    }
    with (directory / "server.log").open("w") as log:
        server = subprocess.Popen([BINARY], env=env, stdout=log, stderr=log)
        try:
            for _ in range(40):
                probe = subprocess.run(
                    ["curl", "--silent", "--fail", origin + "/health"],
                    stdout=subprocess.DEVNULL,
                )
                if probe.returncode == 0:
                    break
                if server.poll() is not None:
                    raise RuntimeError((directory / "server.log").read_text())
                time.sleep(0.1)
            check_routes(origin, database, directory, evidence)
        finally:
            if server.poll() is None:
                server.terminate()
            server.wait(timeout=10)


def shape(data):
    if isinstance(data, dict):
        return {key: shape(value) for key, value in data.items()}
    if isinstance(data, list):
        return [shape(data[0])] if data else []
    return type(data).__name__.replace("NoneType", "null").replace("str", "string")


def check_routes(origin, database, directory, evidence):
    def request(method, path, expected, payload=None, access=None, label=None):
        result = directory / "curl-body"
        headers = directory / "curl-headers"
        args = [
            "curl", "--silent", "--show-error", "--max-time", "5", "-X", method,
            "-D", str(headers), "-o", str(result), "-w", "%{http_code}", origin + path,
        ]
        if payload is not None:
            args += ["-H", "Content-Type: application/json", "--data-binary", "@-"]
        if access is not None:
            args += ["-H", f"Authorization: Bearer {access}"]
        status = subprocess.run(
            args, input=None if payload is None else json.dumps(payload),
            check=True, text=True, capture_output=True,
        ).stdout
        assert status == str(expected), (method, path.split("?")[0], expected, status)
        print(f"{status} {method} {label or path.split('?')[0]}")
        body = json.loads(result.read_text()) if result.stat().st_size and status not in ("302", "303", "307") else None
        if evidence is not None:
            route, _, query = path.partition("?")
            key = (method, label or route, tuple(sorted(parse_qs(query))), access is not None, status)
            example = {"request": shape(payload), "response": shape(body)}
            if body and "error" in body:
                example["error_code"] = body["error"]["code"]
            if body and "status" in body:
                example["body_status"] = body["status"]
            if body and "outcome" in body:
                example["outcome_status"] = body["outcome"]["status"]
            evidence.setdefault(key, [])
            if example not in evidence[key]:
                evidence[key].append(example)
        return body

    def synthetic_device(name):
        verifier = encode(secrets.token_bytes(32))
        attempt = request("POST", "/v1/auth/attempts", 200, {
            "device_name": name,
            "verifier_digest": encode(hashlib.sha256(verifier.encode()).digest()),
        })
        payload = {"attempt_id": attempt["attempt_id"], "verifier": verifier}
        wrong = {**payload, "verifier": encode(secrets.token_bytes(32))}
        assert request("POST", "/v1/auth/finish", 401, wrong)["error"]["code"] == "sign_in_invalid"
        assert request("POST", "/v1/auth/finish", 200, payload)["status"] == "pending"
        url = urlparse(attempt["browser_url"])
        request("GET", url.path + "?" + url.query, 303)
        location = next(
            value for value in (directory / "curl-headers").read_text().splitlines()
            if value.lower().startswith("location:")
        )
        assert location.startswith("location: https://accounts.google.com/o/oauth2/v2/auth?")
        assert "code_challenge_method=S256" in location and "scope=openid" in location
        request("GET", url.path + "?" + url.query, 401)
        with sqlite3.connect(database) as fixture:
            changed = fixture.execute(
                "UPDATE sign_in_attempt SET phase='approved' WHERE id=? AND phase='browser'",
                (attempt["attempt_id"],),
            ).rowcount
            assert changed == 1
        complete = request("POST", "/v1/auth/finish", 200, payload)
        assert complete["status"] == "complete"
        request("POST", "/v1/auth/finish", 401, payload)
        return complete["credentials"]

    assert request("GET", "/health", 200) == {"status": "ok"}
    assert request("GET", "/v1/sync/status", 401)["error"]["code"] == "device_invalid"
    invalid_state = encode(secrets.token_bytes(32))
    request("GET", "/v1/auth/google/callback?state=" + invalid_state, 401)
    first = synthetic_device("Mac A")
    second = synthetic_device("Mac B")
    access_a = first["access_token"]
    access_b = second["access_token"]
    assert len(request("GET", "/v1/devices", 200, access=access_a)["devices"]) == 2
    assert request("GET", "/v1/sync/status", 200, access=access_a)["full_sync"] is False
    sample = json.loads((ROOT / "samples/sample-data.json").read_text())
    counters = {
        project["id"]: max(
            (task["number"] for task in sample["tasks"] if task["project_id"] == project["id"]),
            default=0,
        ) + 10 for project in sample["projects"]
    }
    seed = {"id": str(uuid4()), "document": json.dumps(sample), "next_task_numbers": counters}
    generation = request("POST", "/v1/sync/bootstrap", 200, seed, access=access_a)["generation"]
    assert request("POST", "/v1/sync/bootstrap", 200, seed, access=access_a)["generation"] == generation
    request("POST", "/v1/sync/bootstrap", 422, {**seed, "id": str(uuid4())}, access=access_a)
    snapshot = request("GET", "/v1/sync/snapshot", 200, access=access_b)
    assert snapshot["cursor"] == 0 and snapshot["next_task_numbers"] == counters

    task_id = str(uuid4())
    lane = sample["lanes"][0]
    create = {
        "id": str(uuid4()), "generation": generation,
        "action": {"kind": "create", "task_id": task_id, "lane_id": lane["id"], "title": "Review sync notes", "at_top": True, "fields": {
            "title": "Review sync notes", "notes": "Initial notes from the create form.",
            "kind": "task", "priority": "medium", "due_date": "2027-01-15",
        }},
    }
    accepted = request("POST", "/v1/sync/push", 200, create, access=access_a)
    assert accepted["outcome"]["task"]["number"] == counters[lane["project_id"]]
    assert accepted["outcome"]["task"]["notes"] == "Initial notes from the create form."
    assert accepted["outcome"]["task"]["due_date"] == "2027-01-15"
    duplicate = request("POST", "/v1/sync/push", 200, create, access=access_b)
    assert duplicate["duplicate"] and duplicate["outcome"] == accepted["outcome"]
    request("POST", "/v1/sync/push", 422, {**create, "action": {**create["action"], "title": "Changed request"}}, access=access_a)
    base = {key: accepted["outcome"]["task"][key] for key in ("title", "notes", "priority", "kind", "due_date")}

    def edit(original, proposed, access):
        return request("POST", "/v1/sync/push", 200, {
            "id": str(uuid4()), "generation": generation,
            "action": {"kind": "edit", "task_id": task_id, "original": original, "proposed": proposed},
        }, access=access)["outcome"]

    assert edit(base, {**base, "notes": "Mac A plans a Friday release."}, access_a)["status"] == "accepted"
    merged = edit(base, {**base, "title": "Review release notes"}, access_b)
    assert merged["task"]["title"] == "Review release notes" and merged["task"]["notes"] == "Mac A plans a Friday release."
    clash = edit(base, {**base, "notes": "Mac B plans a Monday release."}, access_b)
    assert clash["status"] == "conflict" and clash["fields"] == ["notes"]
    assert clash["current"]["notes"] == "Mac A plans a Friday release."
    pull = request("GET", f"/v1/sync/pull?generation={generation}&after=0", 200, access=access_b)
    assert pull["cursor"] == 3 and len(pull["changes"]) == 3
    assert pull["changes"][0]["delta"]["lane_order"][0] == task_id
    assert pull["changes"][1]["delta"]["history"]
    assert request("GET", f"/v1/sync/pull?generation={uuid4()}&after=0", 409, access=access_b)["error"]["code"] == "generation_changed"

    def mutate(action):
        return request("POST", "/v1/sync/push", 200, {
            "id": str(uuid4()), "generation": generation, "action": action,
        }, access=access_a)["outcome"]

    # Pull a fresh view for the move's source and destination preconditions.
    current = json.loads(request("GET", "/v1/sync/snapshot", 200, access=access_b)["document"])
    destination = next(item for item in current["lanes"] if item["project_id"] == lane["project_id"] and item["id"] != lane["id"])
    def order(lane_id):
        return [task["id"] for task in current["tasks"] if task["lane_id"] == lane_id]
    moved = {
        "kind": "move", "task_id": task_id, "from": lane, "to": destination,
        "source_order": order(lane["id"]), "destination_order": order(destination["id"]), "index": 0,
    }
    assert mutate(moved)["task"]["lane_id"] == destination["id"]
    assert mutate(moved)["status"] == "stale_structure"
    after_move = request("GET", f"/v1/sync/pull?generation={generation}&after=3", 200, access=access_b)
    moved_delta = after_move["changes"][0]["delta"]
    assert mutate({"kind":"delete_task", "task":moved_delta["task"], "history":moved_delta["history"], "pin":None})["status"] == "applied"
    assert mutate(create["action"])["status"] == "identity_in_use"

    new_project = dict(current["projects"][0], id=str(uuid4()), key="CQ", name="Curl QA project", sort_order=100)
    new_lanes = [
        {"id":str(uuid4()), "project_id":new_project["id"], "name":name, "status":status, "sort_order":index}
        for index,(name,status) in enumerate([("Backlog","backlog"),("To Do","todo"),("In Progress","doing"),("Done","done")])
    ]
    assert mutate({"kind":"project","original":None,"proposed":new_project,"lanes":new_lanes})["status"] == "applied"
    renamed_project = dict(new_project, name="Curl QA renamed")
    assert mutate({"kind":"project","original":new_project,"proposed":renamed_project,"lanes":[]})["status"] == "applied"
    board_note = {
        "id":str(uuid4()), "project_id":new_project["id"], "kind":"note", "x":20,"y":20,
        "width":160,"height":100,"text":"Curl board note","color":"yellow","version":1,
    }
    board = {"kind":"board","project_id":new_project["id"],"original":[],"proposed":[board_note]}
    assert mutate(board)["status"] == "applied"
    assert mutate(board)["status"] == "stale_structure"
    structure = request("GET", f"/v1/sync/pull?generation={generation}&after=4", 200, access=access_b)
    assert structure["changes"][0]["delta"]["deleted_task"] == task_id
    assert any(d["delta"].get("board_project") == new_project["id"] for d in structure["changes"])

    workspace = request("GET", "/v1/sync/snapshot", 200, access=access_b)
    document = json.loads(workspace["document"])
    added_label = {
        "id": str(uuid4()), "project_id": new_project["id"], "name": "Review",
        "color": "blue", "sort_order": 0,
    }
    document["labels"].append(added_label)
    action = {"kind": "workspace", "base_cursor": workspace["cursor"], "document": json.dumps(document)}
    published = mutate(action)
    assert published["status"] == "applied"
    assert mutate(action)["status"] == "stale_structure"
    result = request("GET", f"/v1/sync/pull?generation={generation}&after={workspace['cursor']}", 200, access=access_b)
    applied = result["changes"][0]["delta"]["workspace"]
    assert applied["cursor"] == published["cursor"]
    assert added_label in json.loads(applied["document"])["labels"]

    replacement = json.loads(applied["document"])
    replacement["projects"] = [row for row in replacement["projects"] if row["id"] == new_project["id"]]
    for table in ("lanes", "labels", "cycles", "modules", "tasks", "pins", "board_items"):
        replacement[table] = [row for row in replacement[table] if row["project_id"] == new_project["id"]]
    replacement["history"] = []
    action = {"kind": "workspace", "base_cursor": applied["cursor"], "document": json.dumps(replacement)}
    published = mutate(action)
    assert published["status"] == "applied"
    replaced = request("GET", "/v1/sync/snapshot", 200, access=access_b)
    assert replaced["cursor"] == published["cursor"]
    assert json.loads(replaced["document"])["projects"] == replacement["projects"]

    refreshed = request("POST", "/v1/auth/refresh", 200, {"refresh_token": second["refresh_token"]})
    assert refreshed["device_id"] == second["device_id"]
    request("POST", "/v1/auth/refresh", 401, {"refresh_token": second["refresh_token"]})
    request("POST", f"/v1/devices/{second['device_id']}/revoke", 204, access=access_a, label="/v1/devices/{id}/revoke")
    request("GET", "/v1/sync/snapshot", 401, access=refreshed["access_token"])
    request("POST", "/v1/auth/sign-out", 204, access=access_a)
    request("GET", "/v1/devices", 401, access=access_a)


def save_contract(path, evidence):
    lines = [
        "# OpenBoard sync pilot API contract",
        "",
        "Observed with curl against a disposable loopback service. Shapes contain types only.",
        "Device sessions used a synthetic provider-completion fixture. Google callback success was not tested.",
        "The sync status response advertises individual pilot capabilities. It does not advertise full sync.",
        "",
        "| Method | Path | Query keys | Bearer sent | HTTP | Observed request and response |",
        "| --- | --- | --- | --- | --- | --- |",
    ]
    for (method, route, query, authorized, status), examples in evidence.items():
        encoded = json.dumps(examples, separators=(",", ":"))
        lines.append(f"| {method} | `{route}` | {', '.join(query) or '—'} | {'yes' if authorized else 'no'} | {status} | `{encoded}` |")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--contract", type=Path)
    arguments = parser.parse_args()
    evidence = {} if arguments.contract else None
    with tempfile.TemporaryDirectory(prefix="openboard-sync-pilot-") as name:
        run(Path(name), evidence)
    if arguments.contract:
        save_contract(arguments.contract, evidence)
