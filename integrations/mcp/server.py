"""Local stdio MCP adapter. Only frozen index metadata leaves this process."""
import json
import sys
from pathlib import Path, PureWindowsPath

PROTOCOL = "2025-06-18"
TOOLS = {
    "get_repository_overview": ("Count indexed files, symbols and edges.", None),
    "find_definition": ("Find definitions by exact name.", "name"),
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
    return index


def safe(path):
    p = PureWindowsPath(path)
    return bool(path) and not p.anchor and ".." not in p.parts and len(path) <= 500


def symbols(index):
    for item in index["symbols"]:
        path = item["file"]
        if safe(path) and item["id"] == f'{path}:{item["start_line"]}':
            yield {k: item[k] for k in ("name", "file", "start_line", "end_line", "id")}


def query(index, name, args):
    key = TOOLS[name][1]
    if not isinstance(args, dict) or set(args) != ({key} if key else set()):
        raise ValueError
    if not key:
        return {k: len(index[k]) for k in ("files", "symbols", "edges")}
    value = args[key]
    if not isinstance(value, str) or not safe(value):
        raise ValueError
    rows = []
    if name in ("find_definition", "get_source_evidence"):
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
    result["limits"] = "Static snapshot. May be stale. Calls are candidates. Test paths are heuristic."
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
    if len(sys.argv) != 2:
        sys.exit("Pass one explicitly selected repository root")
    serve(load(Path(sys.argv[1])), sys.stdin.buffer)
