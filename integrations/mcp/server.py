"""Local stdio MCP adapter. Only frozen index metadata leaves this process."""
import argparse
import json
import re
from collections import deque
import sys
from pathlib import Path, PureWindowsPath

PROTOCOL = "2025-06-18"
TOOLS = {
    "get_repository_overview": ("Count indexed files, symbols and edges.", None),
    "find_definition": ("Find definitions by exact name.", "name"),
    "find_feature": ("Find feature candidates by symbol or file substring.", "query"),
    "get_change_impact": ("Trace possible callers up to six hops from a symbol ID.", "id"),
    "trace_value": ("Look up an explicitly supplied local value trace by identifier.", "name"),
    "compare_revisions": ("Summarize the explicitly supplied revision comparison.", None),
    "get_callers": ("List incoming call candidates for a symbol ID.", "id"),
    "get_execution_path": ("List possible next calls for a symbol ID.", "id"),
    "find_related_tests": ("Find direct callers in test-like paths.", "id"),
    "get_source_evidence": ("Locate a definition by ID without reading source.", "id"),
}


def load(root):
    root = root.resolve(strict=True)
    path = root / ".repowalk" / "index.json"
    if path.resolve(strict=True) != path or not path.is_file():
        raise ValueError("Expected a regular local index")
    with path.open("rb") as stream:
        data = stream.read(128 * 1024 * 1024 + 1)
    if len(data) > 128 * 1024 * 1024:
        raise ValueError("Index exceeds 128 MiB")
    index = json.loads(data)
    if index["version"] != 1 or index["repo_root"] != str(root):
        raise ValueError("Rebuild the index with the absolute repository path")
    # Only operator-supplied exports can populate these slots.
    index.pop("_review", None)
    index["_traces"] = []
    return index


def safe(path):
    p = PureWindowsPath(path)
    return bool(path) and not p.anchor and ".." not in p.parts and len(path) <= 500


def symbols(index):
    for item in index["symbols"]:
        path = item["file"]
        if safe(path) and item["id"] == f'{path}:{item["start_line"]}':
            yield {k: item[k] for k in ("name", "file", "start_line", "end_line", "id")}


def attach(index, path, review=False):
    if not path.is_file():
        raise ValueError("Expected a regular export")
    with path.open("rb") as stream:
        raw = stream.read(4194305)
    if len(raw) > 4194304:
        raise ValueError("Export exceeds 4 MiB")
    data = json.loads(raw)
    if review:
        if not all(re.fullmatch(r"[0-9a-f]{40}(?:[0-9a-f]{24})?", data[k])
                   for k in ("base", "target")):
            raise ValueError("Choose a comparison of two committed revisions")
        rows = []
        for item in data["files"]:
            if not safe(item["path"]) or item["status"] not in ("A", "M", "D", "R", "C", "T"):
                raise ValueError("Unexpected file record")
            rows.append(dict(path=item["path"], status=item["status"],
                             findings=len(item["findings"]), unavailable=bool(item.get("unavailable"))))
        index["_review"] = dict(base=data["base"], target=data["target"], matches=rows[:25],
                                truncated=len(rows) > 25 or bool(data["omitted"]))
    else:
        if (not safe(data["file"]) or data["file"] not in {f["path"] for f in index["files"]}
                or data["direction"] not in ("inputs", "uses", "both") or data["scope"] != "local"
                or not safe(data["name"]) or not isinstance(data["lines"], list)
                or not isinstance(data["guards"], list)
                or not all(type(n) is int and n > 0 for n in
                           [data["line"], data["column"], *data["lines"], *data["guards"]])):
            raise ValueError("Expected a local value export for an indexed file")
        row = {k: data[k] for k in ("file", "name", "line", "column", "direction")}
        row.update(lines=data["lines"][:100], guards=data["guards"][:100],
                   partial=bool(data["partial"]) or max(len(data["lines"]),len(data["guards"])) > 100)
        index["_traces"].append(row)


def impact(graph, locations, value):
    queue = deque([(value, 0, False)])
    seen = {value}
    rows = []
    limited = False
    while queue:
        current, depth, inferred = queue.popleft()
        for caller, line, confidence in graph.get(current, ()):
            if caller in seen:
                continue
            if depth == 6 or len(rows) == 25:
                limited = True
                continue
            seen.add(caller)
            uncertain = inferred or confidence == "NameOnly"
            rows.append(dict(symbol=locations[caller], distance=depth+1, via=current,
                             callLine=line, confidence="NameOnly" if uncertain else "Exact"))
            queue.append((caller, depth+1, uncertain))
    return {"matches": rows, "truncated": limited}


def query(index, name, args):
    key = TOOLS[name][1]
    if not isinstance(args, dict) or set(args) != ({key} if key else set()):
        raise ValueError
    if name == "compare_revisions":
        return dict(index.get("_review", {"available": False, "reason": "No --review export supplied"}))
    if not key:
        return {k: len(index[k]) for k in ("files", "symbols", "edges")}
    value = args[key]
    if not isinstance(value, str) or not safe(value):
        raise ValueError
    rows = []
    if name == "trace_value":
        rows = [r for r in index.get("_traces", []) if r["name"] == value]
        return {"matches": rows[:25], "truncated": len(rows) > 25,
                "available": bool(index.get("_traces")), "scope": "Supplied local traces only"}
    if name == "find_feature":
        for item in symbols(index):
            if value.casefold() in (item["file"] + " " + item["name"]).casefold():
                rows.append(item)
                if len(rows) > 25:
                    break
    elif name in ("find_definition", "get_source_evidence"):
        for item in symbols(index):
            if item[key] == value:
                rows.append(item)
                if len(rows) > 25:
                    break
    else:
        locations = {}
        for item in symbols(index):
            identity = item["id"]
            locations[identity] = None if identity in locations else item
        if not locations.get(value):
            raise ValueError
        outgoing = name == "get_execution_path"
        names = {}
        for item in locations.values():
            if item:
                names.setdefault((item["file"], item["name"]), []).append(item)
        graph = {}
        sites = index.get("call_sites", [])
        for pos, edge in enumerate(index["edges"]):
            if edge["kind"] != "Call" or edge["confidence"] not in ("Exact", "NameOnly"):
                continue
            caller = edge["caller"]
            if caller not in locations:
                # The index stores resolved calls in call-site order before imports.
                # Some parsers record an enclosing name instead of a stable ID.
                if pos >= len(sites):
                    continue
                site = sites[pos]
                line = edge["line"]
                if site["line"] != line or site["enclosing"] != caller:
                    continue
                candidates = names.get((site["file"], caller), [])
                matches = [s for s in candidates if s["start_line"] <= line <= s["end_line"]]
                if len(matches) != 1:
                    continue
                caller = matches[0]["id"]
            if name == "get_change_impact":
                if locations.get(caller) and locations.get(edge["callee"]):
                    graph.setdefault(edge["callee"], []).append((caller, edge["line"], edge["confidence"]))
                continue
            if (caller if outgoing else edge["callee"]) != value:
                continue
            other = locations.get(edge["callee"] if outgoing else caller)
            if not other:
                continue
            if name == "find_related_tests" and "test" not in other["file"].lower():
                continue
            rows.append({"symbol": other, "callLine": edge["line"], "confidence": edge["confidence"]})
            if len(rows) > 25:
                break
        if name == "get_change_impact":
            return impact(graph, locations, value)
    return {"matches": rows[:25], "truncated": len(rows) > 25}


def dispatch(index, method, params):
    if method == "initialize":
        return {"protocolVersion": PROTOCOL, "capabilities": {"tools": {}},
                "serverInfo": {"name": "repowalk-snapshot", "version": "0.1.0"}}
    if method == "ping":
        return {}
    if method == "tools/list":
        tools = []
        for name, (description, key) in TOOLS.items():
            props = {key: {"type": "string", "maxLength": 500}} if key else {}
            tools.append({"name": name, "description": description,
                          "annotations": {"readOnlyHint": True},
                          "inputSchema": {"type": "object", "properties": props,
                                          "required": list(props), "additionalProperties": False}})
        return {"tools": tools}
    if method != "tools/call":
        raise NotImplementedError
    result = query(index, params["name"], params.get("arguments", {}))
    result["indexedAt"] = index["indexed_at"]
    result["limits"] = "Static snapshot. Exports may differ from the index or be stale. Calls are candidates. Test paths are heuristic."
    text = json.dumps(result, allow_nan=False)
    if len(text) > 65536:
        raise ValueError
    return {"content": [{"type": "text", "text": text}]}


def serve(index, stream):
    while line := stream.readline(65537):
        response = {"jsonrpc": "2.0", "id": None}
        try:
            if len(line) > 65536:
                while line and not line.endswith(b"\n"):
                    line = stream.readline(65537)
                raise ValueError
            request = json.loads(line)
            if not isinstance(request, dict) or request.get("jsonrpc") != "2.0":
                raise ValueError
            if "id" not in request:
                continue
            if type(request["id"]) not in (str, int):
                raise ValueError
            response["id"] = request["id"]
            response["result"] = dispatch(index, request["method"], request.get("params", {}))
        except NotImplementedError:
            response["error"] = {"code": -32601, "message": "Unknown method"}
        except json.JSONDecodeError:
            response["error"] = {"code": -32700, "message": "Parse error"}
        except (ValueError, KeyError, TypeError, RecursionError):
            response["error"] = {"code": -32602, "message": "Invalid arguments or ambiguous index entry"}
        print(json.dumps(response), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("root", type=Path)
    parser.add_argument("--trace", type=Path, action="append", default=[])
    parser.add_argument("--review", type=Path)
    options = parser.parse_args()
    if len(options.trace) > 25:
        parser.error("Select at most 25 trace exports")
    snapshot = load(options.root)
    for trace in options.trace:
        attach(snapshot, trace)
    if options.review:
        attach(snapshot, options.review, review=True)
    serve(snapshot, sys.stdin.buffer)
