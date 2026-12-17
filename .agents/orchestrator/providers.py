"""Fresh provider sessions. No transcript or raw error is written to the run log."""

import json
import os
import re
import tempfile
import tomllib
from collections.abc import Callable
from contextlib import ExitStack
from pathlib import Path
from typing import Any

from pydantic import ValidationError

from .models import Plan, Review, Route, Work
from .ollama import local_endpoint
from .process import Stop, execute

type Object = dict[str, Any]


def environment() -> dict[str, str]:
    return {
        k: v
        for k, v in os.environ.items()
        if k
        in {
            "HOME",
            "PATH",
            "USER",
            "LANG",
            "LC_ALL",
            "CARGO_HOME",
            "RUSTUP_HOME",
            "CARGO_TARGET_DIR",
            "VIRTUAL_ENV",
        }
    }


def authenticate(route: Route, cwd: Path, env: dict[str, str], timeout: int) -> None:
    if any(
        v
        and k.startswith(
            (
                "ANTHROPIC_",
                "OPENAI_",
                "AZURE_OPENAI_",
                "CLAUDE_CODE_USE_",
                "CLAUDE_CODE_OAUTH",
                "CODEX_API_",
                "CODEX_AUTH_",
                "CODEX_BASE_URL",
                "CODEX_ACCESS_",
                "CODEX_OSS_",
            )
        )
        for k, v in os.environ.items()
    ):
        raise Stop("ambiguous billing or authentication override")
    if route.provider == "codex":
        code, out, err = execute(["codex", "login", "status"], cwd, env, min(timeout, 15))
        if code or (out + err).strip() != b"Logged in using ChatGPT":
            raise Stop("authentication: saved ChatGPT sign-in required")
        try:
            catalog = json.loads((Path(env["HOME"]) / ".codex/models_cache.json").read_bytes())
            (model,) = [
                m
                for m in catalog["models"]
                if m["slug"] == route.model and m["visibility"] == "list"
            ]
            if route.effort and route.effort not in {
                x["effort"] for x in model["supported_reasoning_levels"]
            }:
                raise ValueError
        except (OSError, ValueError, TypeError, KeyError):
            raise Stop("unavailable Codex model or effort in saved catalog") from None
    else:
        code, out, _ = execute(["claude", "auth", "status", "--json"], cwd, env, min(timeout, 15))
        try:
            info = json.loads(out)
            if (
                not code
                and info["loggedIn"] is True
                and info["authMethod"] == "claude.ai"
                and info["apiProvider"] == "firstParty"
                and info["subscriptionType"] in ("pro", "max", "ultra", "team", "enterprise")
                and not info.get("apiKeySource")
            ):
                return
        except (ValueError, TypeError, KeyError):
            pass
        raise Stop("authentication: Claude plan required")


def failure(message: str) -> Stop:
    if re.search(
        r"usage_limit_reached|you.ve hit your usage limit|subscription quota exhausted|^usage limit reached",
        message,
        re.I,
    ):
        return Stop("quota exhausted")
    if re.search(r"unauthorized|authentication_error|invalid_api_key|not logged in", message, re.I):
        return Stop("authentication failed")
    return Stop("provider failed")


def codex_result(code: int, raw: bytes) -> tuple[str, list[Object]]:
    calls: list[Object] = []
    last = ""
    completed = False
    for line in raw.splitlines():
        event = json.loads(line)
        if event["type"] in ("error", "turn.failed"):
            raise failure(event.get("message") or event.get("error", {}).get("message", ""))
        if event["type"] == "turn.completed":
            completed = True
        if event["type"] == "item.completed":
            item = event["item"]
            if item["type"] == "agent_message":
                last = item["text"]
            if item["type"] == "command_execution" and item.get("exit_code") == 0:
                calls.append(item)
    if code:
        raise Stop("provider failed")
    if not last or not completed:
        raise Stop("malformed output")
    return last, calls


def claude_result(code: int, raw: bytes) -> str:
    event = json.loads(raw)
    if event["type"] != "result":
        raise Stop("malformed output")
    if code or event["is_error"] is not False or event["subtype"] != "success":
        raise failure(event.get("error") or event.get("result", ""))
    return json.dumps(event["structured_output"])


def invoke(
    route: Route,
    cwd: Path,
    prompt: str,
    timeout: int,
    *,
    schema: type[Review] | type[Work] | None = None,
    lock: int | None = None,
    started: Callable[[int], None] | None = None,
) -> tuple[str, list[Object]]:
    env = environment()
    project_config = cwd / ".codex/config.toml"
    if route.provider != "claude" and project_config.exists():
        try:
            settings = tomllib.loads(project_config.read_text())
        except ValueError:
            raise Stop("invalid Codex project configuration") from None
        if settings.keys() - {"agents"}:
            raise Stop("unexpected project provider or tool configuration")
    readonly = schema is not Work
    definition = json.dumps(schema.model_json_schema()) if schema else ""
    with ExitStack() as stack:
        tmp = Path(stack.enter_context(tempfile.TemporaryDirectory()))
        if route.provider == "local":
            try:
                url, _ = stack.enter_context(local_endpoint(route.model))
            except ValueError:
                raise Stop("local model unavailable or unsafe") from None
            home = tmp / "codex"
            home.mkdir()
            env.update(HOME=str(tmp), CODEX_HOME=str(home), CODEX_OSS_BASE_URL=url)
        else:
            authenticate(route, cwd, env, timeout)
        if route.provider == "claude":
            tools = "Read,Glob,Grep" if readonly else "Read,Glob,Grep,Edit,Write"
            argv = [
                "claude",
                "-p",
                "--model",
                route.model,
                "--no-session-persistence",
                "--setting-sources",
                "",
                "--strict-mcp-config",
                "--tools",
                tools,
                "--permission-mode",
                "dontAsk" if readonly else "acceptEdits",
                "--allowedTools",
                "Read,Glob,Grep",
                "--output-format",
                "json",
                "--json-schema",
                definition,
            ]
            if route.effort:
                argv += ["--effort", route.effort]
        else:
            argv = ["codex", "exec"]
            if route.provider == "local":
                argv += ["--oss", "--local-provider", "ollama"]
            else:
                argv += ["-c", 'forced_login_method="chatgpt"', "-c", 'model_provider="openai"']
            argv += [
                "-m",
                route.model,
                "--sandbox",
                "read-only" if readonly else "workspace-write",
                "--ignore-user-config",
                "--ignore-rules",
                "--ephemeral",
                "--json",
                "--skip-git-repo-check",
                "-c",
                "agents.enabled=false",
            ]
            if definition:
                path = tmp / "schema.json"
                path.write_text(definition)
                argv += ["--output-schema", str(path)]
            if route.effort:
                argv += ["-c", f'model_reasoning_effort="{route.effort}"']
            argv += ["-"]
        code, out, _ = execute(argv, cwd, env, timeout, prompt, lock, started)
        try:
            if route.provider == "claude":
                return claude_result(code, out), []
            return codex_result(code, out)
        except (ValueError, TypeError, KeyError, AttributeError):
            raise Stop("provider failed" if code else "malformed output") from None


def dispatch[T: (Plan, Work, Review)](
    route: Route,
    cwd: Path,
    prompt: str,
    timeout: int,
    schema: type[T],
    lock: int,
    started: Callable[[int], None],
) -> T:
    raw, _ = invoke(route, cwd, prompt, timeout, schema=schema, lock=lock, started=started)
    try:
        answer = schema.model_validate_json(raw)
    except ValidationError:
        raise Stop("malformed output") from None
    if re.search(
        r"(?i)sk-[a-z0-9_-]{12,}|bearer\s+\S+|(?:api[_-]?key|password|token|secret)\s*[:=]\s*\S+",
        answer.model_dump_json(),
    ):
        raise Stop("sensitive output rejected")
    return answer
